use super::*;
use kit::{sys::console, testing::*};

/// Sends a form, as a button on the page does. The kit's `visit` only asks for pages.
fn send_form(path: &str, form: &str) {
    console(|c| c.visits.push(format!("POST {path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{form}", form.len())));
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
    see("http://192.168.1.20/");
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
    send_form("/lamp", "colour=green");
    expect(LAMPS[the::<Panel>().lamp].0).to_be("green");
    hear(ARRIVED);
    expect_in(&page(), "url=/");
    expect_in(&open_page("/state"), "green");
});

it!("leaves the lamp alone for a colour that it does not have", {
    start(Panel::default());
    send_form("/lamp", "colour=plaid");
    send_form("/lamp", "");
    expect(the::<Panel>().lamp).to_be(0);
    expect(count(LAMP)).to_be(1);
});

it!("shows a message on the TV and on the page", {
    start(Panel::default());
    send_form("/message", "words=Dinner+is+ready%21");
    see("Dinner is ready!");
    expect_in(&open_page("/"), "Dinner is ready!");
});

it!("never lets a message become a part of the page", {
    start(Panel::default());
    send_form("/message", "words=%3Cscript%3E%26%22");
    see("<script>&\"");
    expect_in(&open_page("/"), "&lt;script&gt;&amp;&quot;");
});

it!("cuts a message that is too long, and keeps it in one line of the answer", {
    start(Panel::default());
    send_form("/message", &format!("words=a%0Ab{}", "c".repeat(200)));
    expect(the::<Panel>().message.len()).to_be(LONGEST_MESSAGE);
    expect(the::<Panel>().message.starts_with("a bc")).to_be(true);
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

it!("reads forms", {
    expect(form::field("a=1&b=2", "b")).to_be(Some("2".to_string()));
    expect(form::field("a=1", "b")).to_be(None);
    expect(form::field("a=caf%C3%A9", "a")).to_be(Some("café".to_string()));
    expect(form::field("a=100%", "a")).to_be(Some("100%".to_string()));
    expect(form::field("a=%zz%4", "a")).to_be(Some("%zz%4".to_string()));
});

it!("breaks long text between words, and long words anywhere", {
    let lines = words::in_lines("one two three four five six seven", 150.0);
    expect(lines.concat()).to_be("one two three four five six seven");
    expect(lines.len()).to_be_above(1);
    for line in &lines[..lines.len() - 1] {
        expect(line.ends_with(' ')).to_be(true);
    }
    expect(words::in_lines(&"W".repeat(40), 150.0).len()).to_be_above(3);
});
