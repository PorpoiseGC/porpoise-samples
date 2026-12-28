//! Makes the shapes, pictures and letters from the files of the first Cubeaway. They are in another repository and are only read.
#[path = "build/baked.rs"]
mod baked;
#[path = "build/pictures.rs"]
mod pictures;
#[path = "build/sounds.rs"]
mod sounds;

use baked::{Baked, Batch, Detail, Mesh};
use porpoise_build::{Assets, Geometry};
use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const FOLDER: &str = "cubeaway/console/data";

fn main() {
    println!("cargo::rerun-if-changed=build");
    porpoise_build::assets_and(|assets| {
        let folder = find_folder()?;
        let read = |name: &str| {
            let file = folder.join(name);
            println!("cargo::rerun-if-changed={}", file.display());
            fs::read(file)
        };
        pictures::write_all(assets, &read("font.bin")?, &read("disc.bin")?)?;
        write_sounds(&read("sound.bin")?, assets)?;
        write_console(&Baked::read(read("model.bin")?)?, assets)
    });
}

/// Looks in the folders around this one.
fn find_folder() -> Result<PathBuf> {
    let here = std::env::current_dir()?;
    let mut folders = here.ancestors().skip(1).map(|folder| folder.join(FOLDER));
    let found = folders.find(|folder| Path::is_file(&folder.join("model.bin")));
    found.ok_or_else(|| format!("{FOLDER} is not beside this repository. It has the shapes of all parts. Get it with: git clone https://github.com/PorpoiseGC/cubeaway").into())
}

/// Both pieces of music, then the effects in the order of `Effect`, and at last the fan.
fn write_sounds(file: &[u8], assets: &mut Assets) -> Result<()> {
    let sounds = sounds::read(file);
    let effects = sounds.len() - 3;
    let effect = |number: usize| format!("EFFECT_{number}");
    let names = ["CALM".into(), "BUSY".into()].into_iter().chain((0..effects).map(effect)).chain(["FAN".into()]);
    for (name, sound) in names.zip(sounds) {
        assets.sound(&name, sound)?;
    }
    let all: Vec<String> = (0..effects).map(|number| format!("&{}", effect(number))).collect();
    assets.code(&format!("pub static EFFECTS: &[&::porpoise::sound::Sound] = &[{}];\n", all.join(", ")));
    Ok(())
}

fn write_console(baked: &Baked, assets: &mut Assets) -> Result<()> {
    let mut schemes = String::new();
    for (i, name) in baked.schemes.iter().enumerate() {
        assets.colours(&format!("SCHEME_{i}"), &baked.colours[i])?;
        assets.colours(&format!("SCHEME_{i}_LIT"), &baked.with_lights_on(i))?;
        write!(schemes, "crate::parts::Scheme {{ name: {name:?}, dark: SCHEME_{i}, lit: SCHEME_{i}_LIT }}, ")?;
    }
    assets.code(&format!("pub static SCHEMES: &[crate::parts::Scheme] = &[{schemes}];\n"));
    assets.code(&format!("pub static GROUPS: &[&str] = &{:?};\n", baked.groups));
    assets.code(&format!("pub static BEND_AT: &[f32] = &{:?};\n", baked.steps));

    let shapes = baked.meshes.iter().enumerate().map(|(i, mesh)| write_mesh(baked, assets, i, mesh));
    let shapes = shapes.collect::<Result<Vec<_>>>()?;
    let mut parts = String::new();
    for part in &baked.parts {
        let shape = usize::try_from(part.mesh).map_err(|_| format!("{} has no shape", part.id))?;
        writeln!(parts, "crate::parts::Part {{ {} shape: {} }},", part.code(), shapes[shape])?;
    }
    assets.code(&format!("pub static PARTS: &[crate::parts::Part] = &[{parts}];\n"));
    Ok(())
}

/// Writes the models of one mesh, and returns the code that names them.
fn write_mesh(baked: &Baked, assets: &mut Assets, number: usize, mesh: &Mesh) -> Result<String> {
    let shape = |triangles| Geometry { triangles, colours: baked.colours[0].clone() };
    let mut code = String::from("crate::parts::Shape { ");
    for (field, batch) in [("body", Batch::Body), ("case", Batch::Case)] {
        write!(code, "{field}: [")?;
        for detail in Detail::ALL {
            let name = format!("MESH_{number}_{detail:?}_{batch:?}").to_uppercase();
            let triangles = baked.triangles(mesh, detail, batch, 0)?;
            if triangles.is_empty() || mesh.bends {
                code.push_str("None, ");
            } else {
                assets.model(&name, shape(triangles))?;
                write!(code, "Some(&{name}), ")?;
            }
        }
        code.push_str("], ");
    }
    if mesh.bends {
        code.push_str("bends: Some([");
        for detail in [Detail::Near, Detail::Far] {
            let name = format!("MESH_{number}_{detail:?}_POSES").to_uppercase();
            let pose = |step| Ok(shape(baked.triangles(mesh, detail, Batch::Body, step)?));
            assets.poses(&name, &(0..baked.steps.len()).map(pose).collect::<Result<Vec<_>>>()?)?;
            write!(code, "&{name}, ")?;
        }
        code.push_str("]), ");
    } else {
        code.push_str("bends: None, ");
    }
    write!(code, "middle: {:?}, half: {:?} }}", mesh.middle, mesh.half)?;
    Ok(code)
}
