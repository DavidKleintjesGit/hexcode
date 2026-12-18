use laravel::testing::prelude::*;

#[laravel::test]
async fn personal_projects_store_requires_an_absolute_folder(app: Application) {
    app.post("/eigen-projecten")
        .json(json!({ "name": "Mijn project", "folder": "relative-folder" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn clean_up_selection_store_requires_a_selection(app: Application) {
    app.post("/opruimselecties")
        .json(json!({}))
        .await
        .assert_unprocessable();
}
