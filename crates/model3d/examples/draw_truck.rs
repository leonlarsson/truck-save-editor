//! Draws a truck of a save copy to a picture, for looking at the models without the app:
//! `cargo run --release -p model3d --example draw_truck -- <game folder> <game.sii> <model or
//! paint job> <out.ppm> [yaw in degrees]`. `all` instead of a model only lists, for the first
//! truck of every model, what couldn't be shown.

use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [game, file, wanted, rest @ ..] = args.as_slice() else {
        eprintln!("usage: draw_truck <game folder> <game.sii> <model | all> [out.ppm] [yaw]");
        std::process::exit(2);
    };
    let document = std::fs::read(file)
        .map_err(|error| error.to_string())
        .and_then(|bytes| sii::read(&bytes).map_err(|error| error.to_string()));
    let document = match document {
        Ok(document) => document,
        Err(error) => {
            eprintln!("{file}: {error}");
            std::process::exit(1);
        }
    };
    let started = Instant::now();
    let mut library = model3d::Library::open(std::path::Path::new(game));
    println!("archives opened in {:?}", started.elapsed());
    let mut seen = Vec::new();
    for vehicle in document
        .units_of_kind("vehicle")
        .chain(document.units_of_kind("trailer"))
    {
        let mut parts = save::vehicle_accessories(&document, &vehicle.id);
        let Some(model) = parts.iter().find_map(|part| {
            let folder = part.data_path.strip_suffix("/data.sii")?;
            folder.rsplit_once('/').map(|(_, model)| model.to_string())
        }) else {
            continue;
        };
        let is_wanted = wanted == "all" || parts.iter().any(|part| part.data_path.contains(wanted));
        if !is_wanted || seen.contains(&model) {
            continue;
        }
        // `EXTRA=<definition>` puts one more part on.
        if let (Ok(extra), Some(mut part)) = (std::env::var("EXTRA"), parts.last().cloned()) {
            part.data_path = extra;
            part.mounted.clear();
            parts.push(part);
        }
        let started = Instant::now();
        // A trailer's row: itself, then the ones it pulls.
        let mut row = save::trailer_chain(&document, &vehicle.id);
        if row.is_empty() {
            row.push(vehicle.id.clone());
        }
        let mut all_parts = vec![parts.clone()];
        let pulled = row.iter().skip(1);
        all_parts.extend(pulled.map(|id| save::vehicle_accessories(&document, id)));
        let scene = model3d::Scene::assemble_row(&mut library, &all_parts);
        let paint: Vec<model3d::Paint> = row
            .iter()
            .map(|id| save::vehicle_paint(&document, id))
            .map(|paint| model3d::Paint::new(&mut library, paint.as_ref()))
            .collect();
        println!(
            "{model}: {} triangles in {:?}, missing: {:?}, unplaced: {:?}",
            scene.triangle_count(),
            started.elapsed(),
            scene.missing,
            scene.unplaced
        );
        if std::env::var("PARTS").is_ok() {
            let started = Instant::now();
            let workshop = model3d::Workshop::read(&mut library, &parts, &scene);
            let worn = model3d::worn_parts(&mut library, &parts);
            let read = started.elapsed();
            let started = Instant::now();
            for slot in workshop.slots() {
                let choices = workshop.choices(&worn, slot, &|_| true);
                let now = worn.iter().find(|part| part.slot == *slot);
                println!(
                    "  {slot}: {} fit, {} bring others, can be empty: {}, now: {:?}",
                    choices.len(),
                    choices
                        .iter()
                        .filter(|choice| !choice.also.is_empty())
                        .count(),
                    workshop.can_be_empty(&worn, slot),
                    now.and_then(|part| part.path.rsplit('/').next()),
                );
                for choice in choices.iter().take(6) {
                    let name = &choice.part.definition.name;
                    println!("    {} {name} ({:?})", choice.part.path, choice.part.dlc);
                }
            }
            println!(
                "  parts read in {read:?}, chosen in {:?}",
                started.elapsed()
            );
        }
        // `BACK=1` puts every part there is on, one at a time, and lists those that leave no way
        // back to the part before.
        if std::env::var("BACK").is_ok() {
            let workshop = model3d::Workshop::read(&mut library, &parts, &scene);
            let worn = model3d::worn_parts(&mut library, &parts);
            let (mut count, mut stuck) = (0, Vec::new());
            for slot in workshop.slots() {
                let Some(before) = worn.iter().find(|part| part.slot == *slot) else {
                    continue;
                };
                for choice in workshop.choices(&worn, slot, &|_| true) {
                    let chosen = gamedata::MountedPart {
                        slot: slot.clone(),
                        path: choice.part.path.clone(),
                        definition: choice.part.definition.clone(),
                    };
                    let mut after = worn.clone();
                    for part in std::iter::once(chosen).chain(choice.also) {
                        after.retain(|old| old.slot != part.slot);
                        after.push(part);
                    }
                    count += 1;
                    let back = workshop.choices(&after, slot, &|_| true);
                    if !back.iter().any(|choice| choice.part.path == before.path) {
                        stuck.push((before.path.clone(), choice.part.path.clone(), back.len()));
                    }
                }
            }
            println!(
                "  {count} swaps, {} with no way back: {stuck:#?}",
                stuck.len()
            );
        }
        // `EMPTY=1` lists the parts there are for it that add nothing to the picture.
        if std::env::var("EMPTY").is_ok() {
            let workshop = model3d::Workshop::read(&mut library, &parts, &scene);
            let is_frame = |path: &str| path.contains("/chassis/") || path.contains("/cabin/");
            let frame: Vec<_> = parts
                .iter()
                .filter(|part| is_frame(&part.data_path))
                .cloned()
                .collect();
            let bare = model3d::Scene::assemble(&mut library, &frame).triangle_count();
            let (mut count, mut empty) = (0, Vec::new());
            for part in workshop.parts() {
                if part.definition.model.is_none() || part.definition.name.is_empty() {
                    continue;
                }
                let mut with = frame.clone();
                let Some(mut extra) = frame.first().cloned() else {
                    continue;
                };
                extra.data_path = part.path.clone();
                with.push(extra);
                let scene = model3d::Scene::assemble(&mut library, &with);
                count += 1;
                if scene.unplaced.is_empty() && scene.triangle_count() == bare {
                    empty.push(&part.path);
                }
            }
            println!("  {count} parts, {} add nothing: {empty:#?}", empty.len());
        }
        // The mounting points whose names start like the slots of what isn't shown.
        for path in &scene.unplaced {
            let slot = path.rsplit('/').nth(1).unwrap_or_default();
            let start = slot.get(..5).unwrap_or(slot);
            let near: Vec<&str> = scene
                .points()
                .into_iter()
                .filter(|point| point.starts_with(start))
                .collect();
            println!("  {slot}: {near:?}");
        }
        if let Ok(slot) = std::env::var("MATERIALS") {
            for part in parts.iter().filter(|part| part.data_path.contains(&slot)) {
                println!(
                    "  {}: {:#?}",
                    part.data_path,
                    library.materials_of(&part.data_path)
                );
            }
        }
        if wanted != "all" {
            let wheels: Vec<&str> = scene
                .points()
                .into_iter()
                .filter(|point| point.starts_with("wheel"))
                .collect();
            println!("  wheels: {wheels:?}");
        }
        // `SPEED=1` times the quick drawing (while it's turned) and the still one, at the sizes of a
        // side panel, a window and a large screen.
        if std::env::var("SPEED").is_ok() {
            for (width, height) in [(600, 360), (1180, 720), (2400, 1250)] {
                let time = |is_smooth: bool, times: u32| {
                    let started = Instant::now();
                    for turn in 0..times {
                        let view = model3d::View {
                            yaw: 0.7 + turn as f32 * 0.05,
                            ..Default::default()
                        };
                        scene.draw(&paint, &view, width, height, [24; 3], is_smooth);
                    }
                    started.elapsed() / times
                };
                println!(
                    "  {width}x{height}: {:?} turning, {:?} still, {} triangles",
                    time(false, 10),
                    time(true, 2),
                    scene.triangle_count()
                );
            }
        }
        seen.push(model);
        if let Some(out) = rest.first() {
            let (width, height) = (1000, 640);
            let yaw = rest.get(1).and_then(|yaw| yaw.parse::<f32>().ok());
            let view = model3d::View {
                yaw: yaw.unwrap_or(40.0).to_radians(),
                ..Default::default()
            };
            let started = Instant::now();
            scene.draw(&paint, &view, width, height, [24, 24, 24], false);
            let quick = started.elapsed();
            let pixels = scene.draw(&paint, &view, width, height, [24, 24, 24], true);
            println!(
                "drawn in {quick:?}, smooth in {:?}",
                started.elapsed() - quick
            );
            let mut picture = format!("P6 {width} {height} 255\n").into_bytes();
            for pixel in pixels.as_chunks::<4>().0 {
                picture.extend([pixel[2], pixel[1], pixel[0]]);
            }
            if let Err(error) = std::fs::write(out, picture) {
                eprintln!("{out}: {error}");
            }
            if wanted != "all" {
                break;
            }
        }
    }
}
