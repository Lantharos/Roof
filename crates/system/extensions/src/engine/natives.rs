use crate::engine::Timers;
use crate::ops::Ops;

pub(super) fn install(scope: &mut v8::PinScope, context: v8::Local<v8::Context>) {
    let roof = v8::Object::new(scope);
    let natives = [
        ("log", v8::Function::new(scope, log)),
        ("sync", v8::Function::new(scope, sync)),
        ("send", v8::Function::new(scope, send)),
        ("timer", v8::Function::new(scope, timer)),
        ("cancelTimer", v8::Function::new(scope, cancel_timer)),
        ("load", v8::Function::new(scope, load)),
        ("zoneChanged", v8::Function::new(scope, zone_changed)),
    ];
    for (name, function) in natives {
        let name = v8::String::new(scope, name).expect("short");
        roof.set(
            scope,
            name.into(),
            function.expect("natives compile").into(),
        );
    }
    let key = v8::String::new(scope, "roof").expect("short");
    context.global(scope).set(scope, key.into(), roof.into());
}

pub(super) fn global<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<v8::Context>,
) -> v8::Local<'s, v8::Object> {
    let key = v8::String::new(scope, "roof").expect("short");
    context
        .global(scope)
        .get(scope, key.into())
        .and_then(|value| value.to_object(scope))
        .expect("installed at startup")
}

fn throw(scope: &mut v8::PinScope, message: &str) {
    let message = v8::String::new(scope, message).expect("messages are short");
    let error = v8::Exception::error(scope, message);
    scope.throw_exception(error);
}

fn log(scope: &mut v8::PinScope, arguments: v8::FunctionCallbackArguments, _: v8::ReturnValue) {
    eprintln!("{}", arguments.get(0).to_rust_string_lossy(scope));
}

fn sync(
    scope: &mut v8::PinScope,
    arguments: v8::FunctionCallbackArguments,
    mut result: v8::ReturnValue,
) {
    let op = arguments.get(0).to_rust_string_lossy(scope);
    let json = arguments.get(1).to_rust_string_lossy(scope);
    let ops = scope.get_slot_mut::<Ops>().expect("set at startup");
    match ops.sync(&op, &json) {
        Ok(answer) => {
            let answer = v8::String::new(scope, &answer).expect("answers fit");
            result.set(answer.into());
        }
        Err(error) => throw(scope, &error),
    }
}

fn send(scope: &mut v8::PinScope, arguments: v8::FunctionCallbackArguments, _: v8::ReturnValue) {
    let op = arguments.get(0).to_rust_string_lossy(scope);
    let id = arguments.get(1).number_value(scope).unwrap_or_default() as u64;
    let json = arguments.get(2).to_rust_string_lossy(scope);
    scope
        .get_slot_mut::<Ops>()
        .expect("set at startup")
        .send(&op, id, &json);
}

fn timer(scope: &mut v8::PinScope, arguments: v8::FunctionCallbackArguments, _: v8::ReturnValue) {
    let id = arguments.get(0).number_value(scope).unwrap_or_default() as u64;
    let milliseconds = arguments.get(1).number_value(scope).unwrap_or_default();
    scope
        .get_slot_mut::<Timers>()
        .expect("set at startup")
        .add(id, milliseconds);
}

fn cancel_timer(
    scope: &mut v8::PinScope,
    arguments: v8::FunctionCallbackArguments,
    _: v8::ReturnValue,
) {
    let id = arguments.get(0).number_value(scope).unwrap_or_default() as u64;
    scope
        .get_slot_mut::<Timers>()
        .expect("set at startup")
        .cancel(id);
}

fn zone_changed(scope: &mut v8::PinScope, _: v8::FunctionCallbackArguments, _: v8::ReturnValue) {
    scope.date_time_configuration_change_notification(v8::TimeZoneDetection::Redetect);
}

fn load<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    arguments: v8::FunctionCallbackArguments<'s>,
    mut result: v8::ReturnValue,
) {
    let Ok(source) = v8::Local::<v8::String>::try_from(arguments.get(0)) else {
        return throw(scope, "a module is text");
    };
    let name = arguments.get(1);
    let origin = v8::ScriptOrigin::new(scope, name, 0, 0, false, 0, None, false, false, true, None);
    let mut source = v8::script_compiler::Source::new(source, Some(&origin));
    let Some(module) = v8::script_compiler::compile_module(scope, &mut source) else {
        return;
    };
    if module.get_module_requests().length() > 0 {
        return throw(
            scope,
            "extension.js imports other modules; bundle it into one file",
        );
    }
    if module.instantiate_module(scope, refuse_imports).is_none() {
        return;
    }
    let Some(evaluated) = module.evaluate(scope) else {
        return;
    };
    let namespace = module.get_module_namespace();
    let pair = v8::Array::new_with_elements(scope, &[evaluated, namespace]);
    result.set(pair.into());
}

fn refuse_imports<'s>(
    _: v8::Local<'s, v8::Context>,
    _: v8::Local<'s, v8::String>,
    _: v8::Local<'s, v8::FixedArray>,
    _: v8::Local<'s, v8::Module>,
) -> Option<v8::Local<'s, v8::Module>> {
    None
}
