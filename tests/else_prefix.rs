use handlebars::Handlebars;
use handlebars::testing::TestHandlebars;
use serde_json::json;

#[test]
fn test_name_starting_with_else() {
    let mut hbs = Handlebars::new();
    let data = json!({"a": true, "b": true, "elsewhere": "E", "else_value": "V", "where": true});

    hbs.register("t0", "{{elsewhere}} {{~else_value~}} ");
    hbs.assert_render("t0", &data, "EV");

    hbs.register("t1", "{{#if a}}{{elsewhere}}{{/if}}");
    hbs.assert_render("t1", &data, "E");

    hbs.register("t2", "{{#unless a}}1{{else if b}}2{{elsewhere}}{{else}}3{{/unless}}");
    hbs.assert_render("t2", &data, "2E");
}
