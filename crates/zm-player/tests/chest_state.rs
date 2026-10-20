use ruffle_core::{LoadBehavior, PlayerBuilder, backend::log::LogBackend, tag_utils::SwfMovie};
use ruffle_core::{
    context::UpdateContext,
    external::{ExternalInterfaceProvider, Value},
};
use std::sync::{Arc, Mutex};

struct External(Arc<Mutex<Vec<String>>>);
impl ExternalInterfaceProvider for External {
    fn call_method(&self, _context: &mut UpdateContext<'_>, name: &str, _args: &[Value]) -> Value {
        panic!("read-only probe must not call a host method: {name}");
    }
    fn on_callback_available(&self, name: &str) {
        self.0.lock().unwrap().push(name.to_owned());
    }
    fn get_id(&self) -> Option<String> {
        None
    }
}

struct TestLog(Arc<Mutex<Vec<String>>>);
impl LogBackend for TestLog {
    fn avm_warning(&self, message: &str) {
        panic!("AVM warning: {message}");
    }
    fn avm_trace(&self, message: &str) {
        self.0.lock().unwrap().push(message.to_owned());
    }
}

#[test]
fn production_probe_observes_both_battle_modes_without_changing_spawn_or_death_state() {
    let source = include_bytes!("fixtures/ChestStateProbe.swf");
    let bridge = include_bytes!("../../../assets/bridge/ZmLinuxZm5Bridge.abc");
    assert!(
        source.windows(bridge.len()).any(|bytes| bytes == bridge),
        "rebuild the fixture against the current production bridge"
    );
    for behavior in [LoadBehavior::Blocking, zm_player::game_load_behavior()] {
        let log = Arc::new(Mutex::new(Vec::new()));
        let callbacks = Arc::new(Mutex::new(Vec::new()));
        let player = PlayerBuilder::new()
            .with_movie(
                SwfMovie::from_data(
                    include_bytes!("fixtures/ChestStateProbe.swf"),
                    "file:///ChestStateProbe.swf".into(),
                    None,
                    None,
                )
                .unwrap(),
            )
            .with_log(TestLog(log.clone()))
            .with_external_interface(Box::new(External(callbacks.clone())))
            .with_autoplay(true)
            .with_load_behavior(behavior)
            .build();
        for _ in 0..3 {
            player.lock().unwrap().run_frame();
        }
        assert_eq!(*log.lock().unwrap(), ["CHEST_STATE_PROBE_OK"]);
        assert!(
            callbacks
                .lock()
                .unwrap()
                .iter()
                .any(|name| name == "zmLinuxReadChestState")
        );
        let state = player
            .lock()
            .unwrap()
            .call_internal_interface("zmLinuxReadChestState", std::iter::empty::<Value>());
        assert!(
            matches!(&state, Value::String(s) if s.contains("chest1=created:1/1,dead:1,deleted:1,triggered:true,pending:0,visible:1,attached:0"))
        );
        let repeated = player
            .lock()
            .unwrap()
            .call_internal_interface("zmLinuxReadChestState", std::iter::empty::<Value>());
        assert!(matches!((state, repeated), (Value::String(a), Value::String(b)) if a == b));
    }
}
