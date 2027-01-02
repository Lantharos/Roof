mod natives;
mod timers;
mod watchdog;

use std::time::{Duration, Instant};

use adler_engine::{Interface, Tasks, Workers};
pub use timers::Timers;

use crate::Error;
use crate::inbox::Message;
use crate::ops::Ops;
use watchdog::Watchdog;

#[derive(Default)]
pub(super) struct Callbacks {
    pub(super) receive: Option<v8::Global<v8::Function>>,
    pub(super) fire: Option<v8::Global<v8::Function>>,
}

pub struct Engine {
    tasks: &'static Tasks,
    isolate: v8::OwnedIsolate,
    context: v8::Global<v8::Context>,
}

impl Engine {
    pub fn new(
        runtime: Interface,
        ops: Ops,
        longest_call: Option<Duration>,
    ) -> Result<Self, Error> {
        let (workers, heap_limit, code_limit) = if ops.isolated() {
            (Workers::One, 192 << 20, 64 << 20)
        } else {
            (Workers::PerCore, 512 << 20, 128 << 20)
        };
        let tasks = adler_engine::start(workers);
        let params = v8::CreateParams::default()
            .heap_limits(0, heap_limit)
            .set_code_range_size_in_bytes(code_limit);
        let mut isolate = v8::Isolate::new(params);
        isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
        isolate.set_slot(ops);
        isolate.set_slot(Timers::default());
        isolate.set_slot(Callbacks::default());
        let context = {
            v8::scope!(let scope, &mut isolate);
            let context = v8::Context::new(scope, Default::default());
            let scope = &mut v8::ContextScope::new(scope, context);
            natives::install(scope, context);
            v8::Global::new(scope, context)
        };
        let mut engine = Self {
            tasks,
            isolate,
            context,
        };
        engine.evaluate(runtime)?;
        {
            v8::scope!(let scope, &mut engine.isolate);
            let context = v8::Local::new(scope, &engine.context);
            let scope = &mut v8::ContextScope::new(scope, context);
            natives::hide(scope, context);
        }
        let callbacks = engine
            .isolate
            .get_slot::<Callbacks>()
            .expect("set at startup");
        if callbacks.receive.is_none() || callbacks.fire.is_none() {
            return Err("the runtime never registered its callbacks".into());
        }
        if let Some(limit) = longest_call {
            Watchdog::start(&mut engine.isolate, engine.context.clone(), limit)?;
        }
        Ok(engine)
    }

    pub fn ops(&mut self) -> &mut Ops {
        self.isolate.get_slot_mut::<Ops>().expect("set at startup")
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.isolate
            .get_slot::<Timers>()
            .expect("set at startup")
            .next_deadline()
            .into_iter()
            .chain(self.tasks.next_deadline())
            .min()
    }

    pub fn tasks(&self) -> &'static Tasks {
        self.tasks
    }

    pub fn run_tasks(&mut self) {
        self.tasks.run_due(&mut self.isolate);
    }

    pub fn fire_due(&mut self) -> Result<(), Error> {
        let due = self
            .isolate
            .get_slot_mut::<Timers>()
            .expect("set at startup")
            .take_due(Instant::now());
        if due.is_empty() {
            return Ok(());
        }
        self.call(
            |callbacks| callbacks.fire.clone(),
            |scope| {
                let ids: Vec<v8::Local<v8::Value>> = due
                    .iter()
                    .map(|&id| v8::Number::new(scope, id as f64).into())
                    .collect();
                Ok([v8::Array::new_with_elements(scope, &ids).into()])
            },
        )
    }

    pub fn receive(&mut self, message: Message) -> Result<(), Error> {
        let asked = match &message {
            Message::Service(id, _) => Some(*id),
            _ => None,
        };
        let (kind, id, json) = match message {
            Message::Graphics(socket) => {
                let ops = self.ops();
                ops.graphics = Some(socket);
                ops.undrawn.clear();
                ("event", self.ops().visuals, r#"{"connected":true}"#.into())
            }
            Message::Reply(id, json) => ("reply", id, json),
            Message::Failed(id, error) => ("failed", id, serde_json::to_string(&error)?),
            Message::Event(id, json) => ("event", id, json),
            Message::Service(id, json) => ("service", id, json),
            Message::Stopped(owner) => ("stopped", 0, serde_json::to_string(&owner)?),
        };
        let received = self.call(
            |callbacks| callbacks.receive.clone(),
            |scope| {
                let kind = v8::String::new(scope, kind).ok_or("kind is too large")?;
                let id = v8::Number::new(scope, id as f64);
                let json = v8::String::new(scope, &json).ok_or("message is too large")?;
                Ok([kind.into(), id.into(), json.into()])
            },
        );
        if let (Some(id), Err(error)) = (asked, &received) {
            self.ops().refuse(id, error.to_string());
        }
        received
    }

    fn evaluate(&mut self, runtime: Interface) -> Result<(), Error> {
        v8::scope!(let scope, &mut self.isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        v8::tc_scope!(let scope, scope);
        if runtime.run(scope).is_none() {
            return Err(exception(scope).into());
        }
        scope.perform_microtask_checkpoint();
        Ok(())
    }

    fn call<const N: usize>(
        &mut self,
        pick: impl FnOnce(&Callbacks) -> Option<v8::Global<v8::Function>>,
        arguments: impl for<'s> FnOnce(
            &mut v8::PinScope<'s, '_>,
        ) -> Result<[v8::Local<'s, v8::Value>; N], Error>,
    ) -> Result<(), Error> {
        let callback = pick(
            self.isolate
                .get_slot::<Callbacks>()
                .expect("set at startup"),
        )
        .ok_or("the runtime never set up its side")?;
        v8::scope!(let scope, &mut self.isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        v8::tc_scope!(let scope, scope);
        let function = v8::Local::new(scope, &callback);
        let receiver = v8::undefined(scope).into();
        let arguments = arguments(scope)?;
        Watchdog::began(scope);
        let called = function.call(scope, receiver, &arguments);
        let mut stopped = Watchdog::stopped(scope);
        if stopped.is_some() {
            scope.reset();
        }
        Watchdog::began(scope);
        scope.perform_microtask_checkpoint();
        stopped = stopped.or(Watchdog::stopped(scope));
        if let Some(owner) = stopped {
            scope.set_continuation_preserved_embedder_data(receiver);
            let ops = scope.get_slot_mut::<Ops>().expect("set at startup");
            ops.stopped(owner);
            return Err("a call took too long and was stopped".into());
        }
        match called {
            Some(_) if !scope.has_caught() => Ok(()),
            _ => Err(exception(scope).into()),
        }
    }
}

fn exception(scope: &mut v8::PinnedRef<'_, v8::TryCatch<'_, '_, v8::HandleScope<'_>>>) -> String {
    let stack = scope.stack_trace().or_else(|| scope.exception());
    stack.map_or_else(
        || "the runtime failed".to_owned(),
        |value| value.to_rust_string_lossy(scope),
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use adler_engine::Interface;

    use super::Engine;
    use crate::inbox::{self, Message};
    use crate::ops::Ops;

    const RUNTIME: Interface = Interface {
        source: "
        const { register, setOwner } = roof;
        const loop = () => { for (;;); };
        const run = {
            called: () => { setOwner('called'); loop(); },
            awaited: () => { setOwner('awaited'); Promise.resolve().then(loop); setOwner(); },
            short: () => {},
        };
        register(kind => run[kind](), () => {});
    ",
        code: &[],
        map: None,
    };

    #[test]
    fn code_that_never_returns_is_stopped_and_named() {
        let (outbox, inbox) = inbox::channel().expect("a pipe");
        let ops = Ops::new(outbox, None, Arc::default());
        let limit = Duration::from_millis(100);
        let mut engine = Engine::new(RUNTIME, ops, Some(limit)).expect("an engine");
        let mut run = |kind: &'static str| {
            engine.call(
                |callbacks| callbacks.receive.clone(),
                |scope| Ok([v8::String::new(scope, kind).expect("short").into()]),
            )
        };
        for owner in ["called", "awaited"] {
            assert!(run(owner).is_err());
            let told = inbox.drain().expect("open");
            assert!(matches!(told.as_slice(), [Message::Stopped(Some(name))] if name == owner));
            assert!(run("short").is_ok());
        }
    }
}
