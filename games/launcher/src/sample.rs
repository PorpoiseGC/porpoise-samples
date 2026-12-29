//! One program on the disc: its words, and its picture when that has arrived.
use porpoise::prelude::*;

const WIDTH: u16 = 288;
const HEIGHT: u16 = 216;

pub struct Sample {
    folder: String,
    pub title: String,
    about: String,
    reading: Pending,
    picture: Option<Canvas>,
}

impl Sample {
    /// From a line of the list: the folder, the title and what it is, with tabs between them.
    fn from_line(line: &str) -> Option<Sample> {
        let mut parts = line.split('\t').map(str::to_owned);
        let (folder, title, about) = (parts.next()?, parts.next()?, parts.next()?);
        let reading = read_file(&format!("programs/{folder}/picture.bin"));
        Some(Sample { folder, title, about, reading, picture: None })
    }

    pub fn program(&self) -> String {
        format!("programs/{}/program.dol", self.folder)
    }

    pub fn receive_picture(&mut self) {
        if let Some(Ok(dots)) = self.reading.take() {
            self.picture = Canvas::from_blocks(WIDTH, HEIGHT, &dots);
        }
    }

    pub fn draw(&self, x: i32, y: i32) {
        rectangle(x - 2, y - 2, WIDTH + 4, HEIGHT + 4, OFF_WHITE.fade(0.25));
        rectangle(x, y, WIDTH, HEIGHT, BLACK);
        if let Some(picture) = &self.picture {
            draw(picture.image().anchor_top_left(), vec2(x, y));
        }
        paragraph(x, y + HEIGHT as i32 + 14, WIDTH, &self.about);
    }
}

pub fn read_list(list: &[u8]) -> Vec<Sample> {
    String::from_utf8_lossy(list).lines().filter_map(Sample::from_line).collect()
}
