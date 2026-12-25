mod natives;
mod timers;

use std::sync::Once;
use std::time::Instant;

pub use timers::Timers;

use crate::Error;
use crate::inbox::Message;
use crate::ops::Ops;

#[derive(Default)]
pub(super) struct Callbacks {
    pub(super) receive: Option<v8::Global<v8::Function>>,
    pub(super) fire: Option<v8::Global<v8::Function>>,
}

const WORKER_PER_CORE: u32 = 0;
const ONE_WORKER: u32 = 1;

pub struct Engine {
    isolate: v8::OwnedIsolate,
    context: v8::Global<v8::Context>,
}

impl Engine {
    pub fn new(runtime: &'static str, ops: Ops) -> Result<Self, Error> {
        static PLATFORM: Once = Once::new();
        let workers = if ops.isolated() {
            ONE_WORKER
        } else {
            WORKER_PER_CORE
        };
        PLATFORM.call_once(|| {
            v8::V8::initialize_platform(v8::new_default_platform(workers, false).make_shared());
            v8::V8::initialize();
        });
        let (heap_limit, code_limit) = if ops.isolated() {
            (192 << 20, 64 << 20)
        } else {
            (512 << 20, 128 << 20)
        };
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
        let mut engine = Self { isolate, context };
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
        };
        self.call(
            |callbacks| callbacks.receive.clone(),
            |scope| {
                let kind = v8::String::new(scope, kind).ok_or("kind is too large")?;
                let id = v8::Number::new(scope, id as f64);
                let json = v8::String::new(scope, &json).ok_or("message is too large")?;
                Ok([kind.into(), id.into(), json.into()])
            },
        )
    }

    fn evaluate(&mut self, source: &'static str) -> Result<(), Error> {
        v8::scope!(let scope, &mut self.isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        v8::tc_scope!(let scope, scope);
        let code = if source.is_ascii() {
            v8::String::new_external_onebyte_static(scope, source.as_bytes())
        } else {
            v8::String::new(scope, source)
        }
        .ok_or("the runtime is too large")?;
        let ran = v8::Script::compile(scope, code, None).and_then(|script| script.run(scope));
        if ran.is_none() {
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
        let called = function.call(scope, receiver, &arguments);
        scope.perform_microtask_checkpoint();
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
