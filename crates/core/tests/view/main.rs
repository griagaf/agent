//! Снимки сцен учебного списка покупок.

use mentor_core::view::View;

fn snapshot(name: &str, view: View) {
    insta::with_settings!({
        snapshot_path => "../../../../fixtures/views",
        prepend_module_to_snapshot => false
    }, {
        insta::assert_binary_snapshot!(name, serde_json::to_vec_pretty(&view).unwrap());
    });
}

#[test]
fn task_status_preserves_version_and_message() {
    snapshot("waiting.json", View::waiting(1));
    snapshot("offline.json", View::offline(3));
    snapshot("succeeded.json", View::succeeded(4));
    snapshot("done.json", View::done(7));
}

mod step;
