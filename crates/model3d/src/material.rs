//! A material (`.mat`): how a surface is drawn. The game has hundreds of effects; what matters here
//! is whether it's the truck's paint, glass, something with holes in it, or plain.

use std::sync::Arc;

use crate::library::Picture;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Surface {
    #[default]
    Plain,
    /// In the truck's paint.
    Paint,
    /// Holes where its picture is see-through (grilles, badges).
    CutOut,
    Glass,
    /// Shadows and lights' glow, which are drawn by the game's own lighting.
    Hidden,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Material {
    pub surface: Surface,
    pub colour: [f32; 3],
    /// How strong its highlight is, and how small.
    pub shine: f32,
    pub sharpness: f32,
    /// How much of its surroundings it reflects (chrome: about 1).
    pub mirror: f32,
    pub picture: Option<Arc<Picture>>,
    /// Whether it takes its part's own colour (`…paint.rfx`: painted rims and trim).
    pub takes_part_colour: bool,
    /// Whose paint it's in: the vehicle's place in a row of trailers.
    pub painted_as: usize,
}

/// The numbers of a `name : { 1, 2, 3 }` line, or of a `name : 1` one.
fn numbers(text: &str, name: &str) -> Vec<f32> {
    text.lines()
        .find_map(|line| {
            let (field, value) = line.split_once(':')?;
            (field.trim().trim_matches('"') == name).then_some(value)
        })
        .map(|value| {
            value
                .trim()
                .trim_matches(['{', '}'])
                .split(',')
                .filter_map(|number| number.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

impl Material {
    /// Reads a material, and the path of its picture (`texture_base`).
    pub fn parse(text: &str) -> (Self, Option<String>) {
        let mut quoted = text.split('"').skip(1).step_by(2);
        let effect = quoted.next().unwrap_or_default();
        let has = |word: &str| effect.contains(word);
        // Effects that only make a shadow (`shadowonly`, `fakeshadow`). One with `.shadow.` in it
        // is for something shadows fall on, like any other, and `decalshadow` is a flat picture.
        let is_shadow = effect
            .split('.')
            .any(|word| word.contains("shadow") && word != "shadow" && word != "decalshadow");
        let surface = if effect.is_empty()
            || effect == "eut2.none"
            || is_shadow
            || ["flare", "light.", "lightmap.night"].into_iter().any(has)
        {
            Surface::Hidden
        } else if has("glass") {
            Surface::Glass
        } else if has("truckpaint") {
            Surface::Paint
        } else if [".a8", "alpha", ".over", "mask", "decal"]
            .into_iter()
            .any(has)
        {
            Surface::CutOut
        } else {
            Surface::Plain
        };
        let three = |name: &str| -> Option<[f32; 3]> { numbers(text, name).try_into().ok() };
        let material = Self {
            surface,
            colour: three("diffuse").unwrap_or([1.0; 3]),
            shine: three("specular").map_or(0.2, |parts| parts[1]),
            sharpness: numbers(text, "shininess").first().copied().unwrap_or(20.0),
            mirror: three("env_factor").map_or(0.0, |parts| parts[1]),
            picture: None,
            painted_as: 0,
            takes_part_colour: surface != Surface::Paint && has(".paint"),
        };
        let picture = text.find("\"texture_base\"").and_then(|at| {
            text.get(at..)?
                .split('"')
                .nth(3)
                .map(str::to_string)
                .filter(|path| !path.is_empty())
        });
        (material, picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHROME: &str = "effect : \"eut2.dif.spec.add.env.rfx\" {\n\tdiffuse : { 0.5 , 0.4 , 0.3 }\n\tspecular : { 0.1 , 0.9 , 0.1 }\n\tshininess : 80\n\tenv_factor : { 1 , 1.2 , 1 }\n\ttexture : \"texture_base\" {\n\t\tsource : \"/vehicle/a.tobj\"\n\t}\n}\n";

    #[test]
    fn reads_a_material() {
        let (material, picture) = Material::parse(CHROME);
        assert_eq!(material.surface, Surface::Plain);
        assert_eq!(material.colour, [0.5, 0.4, 0.3]);
        assert_eq!((material.shine, material.sharpness), (0.9, 80.0));
        assert_eq!(material.mirror, 1.2);
        assert_eq!(picture.as_deref(), Some("/vehicle/a.tobj"));
    }

    #[test]
    fn painted_parts_take_their_own_colour() {
        let takes = |effect: &str| {
            Material::parse(&format!("effect : \"{effect}\" {{\n}}"))
                .0
                .takes_part_colour
        };
        assert!(takes("eut2.dif.spec.add.env.paint.rfx"));
        assert!(!takes("eut2.truckpaint.rfx") && !takes("eut2.dif.spec.rfx"));
    }

    #[test]
    fn knows_surfaces_by_their_effect() {
        let surface = |effect: &str| {
            Material::parse(&format!("effect : \"{effect}\" {{\n}}"))
                .0
                .surface
        };
        assert_eq!(surface("eut2.truckpaint.rfx"), Surface::Paint);
        assert_eq!(surface("eut2.glass.rfx"), Surface::Glass);
        assert_eq!(surface("eut2.dif.spec.over.rfx"), Surface::CutOut);
        assert_eq!(surface("eut2.shadowonly.rfx"), Surface::Hidden);
        assert_eq!(surface("eut2.fakeshadow.rfx"), Surface::Hidden);
        assert_eq!(surface("eut2.decalshadow.rfx"), Surface::CutOut);
        let chrome = "eut2.dif.spec.add.env.nofresnel.shadow.rfx";
        assert_eq!(surface(chrome), Surface::Plain);
        assert_eq!(Material::parse("").0.surface, Surface::Hidden);
    }
}
