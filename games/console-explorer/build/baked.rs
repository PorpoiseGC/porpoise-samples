//! Reads the baked file. Everything in it is big-endian, and offsets count from its start. The first explorer describes it in `source/model.h`.
use porpoise_build::Triangle;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const MARK: u32 = 0x47435833;
const DETAILS: usize = 5;
const BATCHES: usize = 2;
const MESH_BYTES: usize = (12 + DETAILS * (2 + BATCHES * 5)) * 4;
const PART_BYTES: usize = 19 * 4;
const PIECE_BYTES: usize = 52;

/// How much detail. `Outside` and `Close` are what can be seen of `Far` and `Near` while the console is whole.
#[derive(Clone, Copy, Debug)]
pub enum Detail {
    Near = 0,
    Far = 1,
    Outside = 2,
    Coarse = 3,
    Close = 4,
}

impl Detail {
    pub const ALL: [Detail; 5] = [Detail::Near, Detail::Far, Detail::Outside, Detail::Coarse, Detail::Close];
}

/// The case is apart from the rest, so that one can see through it.
#[derive(Clone, Copy, Debug)]
pub enum Batch {
    Body = 0,
    Case = 1,
}

pub struct Baked {
    file: Vec<u8>,
    pub meshes: Vec<Mesh>,
    pub parts: Vec<BakedPart>,
    pub groups: Vec<String>,
    pub schemes: Vec<String>,
    /// For each scheme, all colours: red, green, blue, and how glossy it is.
    pub colours: Vec<Vec<[u8; 4]>>,
    /// How far apart the console is for each shape of a cable.
    pub steps: Vec<f32>,
    lights: [usize; 5],
}

pub struct Mesh {
    at: usize,
    scale: f32,
    pub middle: [f32; 3],
    /// From the middle to the sides of the box around it.
    pub half: [f32; 3],
    /// Cables have a shape for each step.
    pub bends: bool,
}

pub struct BakedPart {
    pub mesh: i32,
    pub id: String,
    line: String,
}

impl BakedPart {
    /// The fields of `Part` in `src/parts.rs`, apart from its shape.
    pub fn code(&self) -> &str {
        &self.line
    }
}

impl Baked {
    pub fn read(file: Vec<u8>) -> Result<Baked> {
        let mut baked = Baked {
            file,
            meshes: vec![],
            parts: vec![],
            groups: vec![],
            schemes: vec![],
            colours: vec![],
            steps: vec![],
            lights: [0; 5],
        };
        if baked.number(0) != MARK {
            return Err("this is not a baked model".into());
        }
        let header: Vec<usize> = (0..20).map(|i| baked.offset(4 * i)).collect();
        let (meshes, parts, schemes) = (header[3], header[5], header[9]);
        let (scheme_count, colour_count, groups) = (header[8], header[10], header[12]);
        baked.lights = std::array::from_fn(|i| header[15 + i]);
        baked.steps = (0..header[13]).map(|i| baked.decimal(header[14] + 4 * i)).collect();
        baked.groups = (0..header[11]).map(|i| baked.words(baked.offset(groups + 4 * i))).collect();
        for i in 0..scheme_count {
            let start = baked.offset(schemes + 4 * i);
            let colour = |n: usize| {
                [
                    baked.file[start + 4 * n],
                    baked.file[start + 4 * n + 1],
                    baked.file[start + 4 * n + 2],
                    baked.file[start + 4 * n + 3],
                ]
            };
            baked.colours.push((0..colour_count).map(colour).collect());
            baked.schemes.push(baked.words(baked.offset(schemes + 4 * (scheme_count + i))));
        }
        baked.meshes = (0..header[2]).map(|i| baked.mesh(meshes + i * MESH_BYTES)).collect();
        baked.parts = (0..header[4]).map(|i| baked.part(parts + i * PART_BYTES)).collect();
        Ok(baked)
    }

    /// The power light and those of the adapters.
    pub fn with_lights_on(&self, scheme: usize) -> Vec<[u8; 4]> {
        const AMBER: [u8; 4] = [255, 176, 60, 255];
        const GREEN: [u8; 4] = [90, 255, 120, 255];
        const YELLOW: [u8; 4] = [255, 220, 80, 255];
        let mut colours = self.colours[scheme].clone();
        for (light, colour) in self.lights.iter().zip([AMBER, AMBER, GREEN, YELLOW, GREEN]) {
            colours[*light] = colour;
        }
        colours
    }

    fn mesh(&self, at: usize) -> Mesh {
        Mesh {
            at,
            scale: self.decimal(at),
            middle: self.place(at + 4),
            half: self.place(at + 16),
            bends: self.offset(at + 44) != 0,
        }
    }

    fn part(&self, at: usize) -> BakedPart {
        let (mesh, parent) = (self.number(at) as i32, self.number(at + 4) as i32);
        let (fits, group, seen) = (self.number(at + 8), self.number(at + 12), self.number(at + 16));
        let words = |i: usize| self.words(self.offset(at + 20 + 4 * i));
        let (id, name, about, first) = (words(0), words(1), words(2), words(3));
        let (home, apart) = (self.place(at + 36), self.place(at + 48));
        let turn: [f32; 4] = std::array::from_fn(|i| self.decimal(at + 60 + 4 * i));
        let parent = if parent < 0 { "None".to_string() } else { format!("Some({parent})") };
        let line = format!(
            "id: {id:?}, name: {name:?}, about: {about:?}, first: {first:?}, group: {group}, parent: {parent}, \
             fits: {fits}, seen: {seen}, home: {home:?}, apart: {apart:?}, turn: {turn:?},"
        );
        BakedPart { mesh, id, line }
    }

    /// The triangles of a mesh in millimetres. `step` only counts for cables.
    pub fn triangles(&self, mesh: &Mesh, detail: Detail, batch: Batch, step: usize) -> Result<Vec<Triangle>> {
        let list = mesh.at + 48 + detail as usize * (2 + BATCHES * 5) * 4;
        let batch = list + 8 + batch as usize * 20;
        let (mut at, pieces, count) = (self.offset(batch), self.offset(batch + 12), self.offset(batch + 16));
        let keys = self.offset(mesh.at + 44);
        let tables = if mesh.bends {
            (self.offset(keys + 4 * step), self.offset(keys + 4 * (self.steps.len() + step)))
        } else {
            (self.offset(list), 0)
        };
        let mut out = Vec::new();
        for piece in 0..count {
            let size = self.offset(pieces + piece * PIECE_BYTES);
            self.commands(at, at + size, mesh, tables, &mut out)?;
            at += size;
        }
        Ok(out)
    }

    /// Strips and single triangles, as the graphics chip reads them.
    fn commands(
        &self, mut at: usize, end: usize, mesh: &Mesh, tables: (usize, usize), out: &mut Vec<Triangle>,
    ) -> Result<()> {
        let step = if mesh.bends { 5 } else { 6 };
        while at < end && self.file[at] != 0 {
            let (command, count) = (self.file[at] & 0xF8, self.short(at + 1) as u16 as usize);
            let corners: Vec<_> = (0..count).map(|i| self.corner(at + 3 + i * step, mesh, tables)).collect();
            match command {
                0x98 => out.extend(corners.windows(3).enumerate().map(|(i, three)| {
                    if i % 2 == 0 {
                        triangle(three[0], three[1], three[2])
                    } else {
                        triangle(three[1], three[0], three[2])
                    }
                })),
                0x90 => out.extend(corners.chunks(3).map(|three| triangle(three[0], three[1], three[2]))),
                other => return Err(format!("an unknown command, {other:#x}").into()),
            }
            at += 3 + count * step;
        }
        Ok(())
    }

    fn corner(&self, at: usize, mesh: &Mesh, (places, normals): (usize, usize)) -> Corner {
        let place = places + 6 * self.short(at) as u16 as usize;
        let place = std::array::from_fn(|i| self.short(place + 2 * i) as f32 * mesh.scale + mesh.middle[i]);
        // A normal shorter than one means less light: the file darkens seams, vents and sockets that way.
        let normal = if mesh.bends {
            let normal = normals + 6 * self.short(at + 2) as u16 as usize;
            std::array::from_fn(|i| self.short(normal + 2 * i) as f32 / 16384.0)
        } else {
            std::array::from_fn(|i| self.file[at + 2 + i] as i8 as f32 / 64.0)
        };
        Corner { place, normal, colour: self.file[at + if mesh.bends { 4 } else { 5 }] }
    }

    fn number(&self, at: usize) -> u32 {
        u32::from_be_bytes(self.file[at..at + 4].try_into().expect("four bytes"))
    }
    fn offset(&self, at: usize) -> usize {
        self.number(at) as usize
    }
    fn decimal(&self, at: usize) -> f32 {
        f32::from_bits(self.number(at))
    }
    fn short(&self, at: usize) -> i16 {
        i16::from_be_bytes([self.file[at], self.file[at + 1]])
    }
    fn place(&self, at: usize) -> [f32; 3] {
        std::array::from_fn(|i| self.decimal(at + 4 * i))
    }
    fn words(&self, at: usize) -> String {
        self.file[at..].iter().take_while(|byte| **byte != 0).map(|byte| *byte as char).collect()
    }
}

#[derive(Clone, Copy)]
struct Corner {
    place: [f32; 3],
    normal: [f32; 3],
    colour: u8,
}

fn triangle(a: Corner, b: Corner, c: Corner) -> Triangle {
    let all = [a, b, c];
    Triangle {
        places: all.map(|corner| corner.place),
        normals: all.map(|corner| corner.normal),
        uvs: [[0.0; 2]; 3],
        colour: a.colour,
    }
}
