use super::*;
use porpoise::testing::*;

fn fill_in(path: &str, form: &str) {
    send_form(path, form);
    wait(1);
}

fn open_page(path: &str) -> String {
    visit(path);
    wait(1);
    page()
}

#[track_caller]
fn expect_in(text: &str, part: &str) {
    assert!(text.contains(part), "\n\"{part}\" is not in:\n{text}\n");
}

it!("says where to find the page", {
    start(Panel::default());
    see("http://192.168.1.20:8080/");
    see("No message yet");
});

it!("sends the page with everything filled in", {
    start(Panel::default());
    let page = open_page("/");
    expect_in(&page, "200 OK");
    expect_in(&page, "text/html");
    expect_in(&page, "value=\"green\"");
    expect_in(&page, "The lamp is <b id=\"lamp\">off</b>");
    for place in ["{lamp}", "{reply}", "{message}", "{buttons}"] {
        expect(page.contains(place)).to_be(false);
    }
});

it!("switches the lamp, and sends the browser back", {
    start(Panel::default());
    fill_in("/lamp", "color=green");
    expect(LAMPS[current_scene::<Panel>().lamp].0).to_be("green");
    hear(ARRIVED);
    expect_in(&page(), "Location: /");
    expect_in(&open_page("/state"), "green");
});

it!("leaves the lamp alone for a color that it does not have", {
    start(Panel::default());
    fill_in("/lamp", "color=plaid");
    fill_in("/lamp", "");
    expect(current_scene::<Panel>().lamp).to_be(0);
    expect(count(LAMP)).to_be(1);
});

it!("shows a message on the TV and on the page", {
    start(Panel::default());
    fill_in("/message", "words=Dinner+is+ready%21");
    see("Dinner is ready!");
    expect_in(&open_page("/"), "Dinner is ready!");
});

it!("never lets a message become a part of the page", {
    start(Panel::default());
    fill_in("/message", "words=%3Cscript%3E%26%22");
    see("<script>&\"");
    expect_in(&open_page("/"), "&lt;script&gt;&amp;&quot;");
});

it!("cuts a message that is too long, and keeps it in one line of the answer", {
    start(Panel::default());
    fill_in("/message", &format!("words=a%0Ab{}", "c".repeat(200)));
    expect(current_scene::<Panel>().message.len()).to_be(LONGEST_MESSAGE);
    expect(current_scene::<Panel>().message.starts_with("a bc")).to_be(true);
});

it!("sends the answer that the player chooses", {
    start(Panel::default());
    press(RIGHT);
    see("<  Yes  >");
    expect_in(&open_page("/state"), "Hello!");
    press(A);
    hear(SENT);
    expect_in(&open_page("/state"), "Yes");
    press(LEFT);
    press(LEFT);
    see("<  Come and play  >");
});

it!("says when a page is not there", {
    start(Panel::default());
    expect_in(&open_page("/secret"), "404");
});

it!("keeps the longest message inside its box", {
    start(Panel::default());
    fill_in("/message", &format!("words={}", "W".repeat(LONGEST_MESSAGE)));
    let lines = TINY.lines(&current_scene::<Panel>().message, 380.0).count();
    expect(228 + lines as i32 * TINY.height as i32).to_be_less_than(310);
});

it!("says when there is no network", {
    without_network();
    start(Panel::default());
    see("No network");
});
