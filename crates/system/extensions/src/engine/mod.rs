mod natives;
mod timers;

use std::sync::Once;
use std::time::Instant;

pub use timers::Timers;

use crate::Error;
use crate::inbox::Message;
use crate::ops::Ops;

pub struct Engine {
    isolate: v8::OwnedIsolate,
    context: v8::Global<v8::Context>,
}

impl Engine {
    pub fn new(runtime: &str, ops: Ops) -> Result<Self, Error> {
        static PLATFORM: Once = Once::new();
        PLATFORM.call_once(|| {
            v8::V8::initialize_platform(v8::new_default_platform(0, false).make_shared());
            v8::V8::initialize();
        });
        let mut params = v8::CreateParams::default();
        if ops.isolated() {
            params = params
                .heap_limits(0, 192 << 20)
                .set_code_range_size_in_bytes(64 << 20);
        }
        let mut isolate = v8::Isolate::new(params);
        isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
        isolate.set_slot(ops);
        isolate.set_slot(Timers::default());
        let context = {
            v8::scope!(let scope, &mut isolate);
            let context = v8::Context::new(scope, Default::default());
            let scope = &mut v8::ContextScope::new(scope, context);
            natives::install(scope, context);
            v8::Global::new(scope, context)
        };
        let mut engine = Self { isolate, context };
        engine.evaluate(runtime)?;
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
        self.call("fire", |scope| {
            let ids: Vec<v8::Local<v8::Value>> = due
                .iter()
                .map(|&id| v8::Number::new(scope, id as f64).into())
                .collect();
            vec![v8::Array::new_with_elements(scope, &ids).into()]
        })
    }

    pub fn receive(&mut self, message: Message) -> Result<(), Error> {
        let (kind, id, json) = match message {
            Message::Graphics(socket) => {
                self.ops().graphics = Some(socket);
                ("event", self.ops().visuals, r#"{"connected":true}"#.into())
            }
            Message::Reply(id, json) => ("reply", id, json),
            Message::Failed(id, error) => ("failed", id, serde_json::to_string(&error)?),
            Message::Event(id, json) => ("event", id, json),
            Message::Service(id, json) => ("service", id, json),
        };
        self.call("receive", |scope| {
            let kind = v8::String::new(scope, kind).expect("short");
            let id = v8::Number::new(scope, id as f64);
            let json = v8::String::new(scope, &json).expect("messages are capped");
            vec![kind.into(), id.into(), json.into()]
        })
    }

    fn evaluate(&mut self, source: &str) -> Result<(), Error> {
        v8::scope!(let scope, &mut self.isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        v8::tc_scope!(let scope, scope);
        let code = v8::String::new(scope, source).ok_or("the runtime is too large")?;
        let ran = v8::Script::compile(scope, code, None).and_then(|script| script.run(scope));
        if ran.is_none() {
            return Err(exception(scope).into());
        }
        scope.perform_microtask_checkpoint();
        Ok(())
    }

    fn call(
        &mut self,
        name: &str,
        arguments: impl for<'s> FnOnce(&mut v8::PinScope<'s, '_>) -> Vec<v8::Local<'s, v8::Value>>,
    ) -> Result<(), Error> {
        v8::scope!(let scope, &mut self.isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        v8::tc_scope!(let scope, scope);
        let roof = natives::global(scope, context);
        let key = v8::String::new(scope, name).expect("short");
        let function = roof
            .get(scope, key.into())
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
            .ok_or("the runtime never set up its side")?;
        let arguments = arguments(scope);
        let called = function.call(scope, roof.into(), &arguments);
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
