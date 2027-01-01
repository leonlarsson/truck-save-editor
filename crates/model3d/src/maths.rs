//! The little vector arithmetic the models need: points and directions as `[x, y, z]`, turns as
//! quaternions in the game's order (`[w, x, y, z]`).

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vec3, by: f32) -> Vec3 {
    a.map(|part| part * by)
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

/// The same direction, one long (a zero vector stays zero).
pub fn normal(a: Vec3) -> Vec3 {
    scale(a, 1.0 / length(a).max(1e-9))
}

pub fn rotate(turn: Quat, v: Vec3) -> Vec3 {
    let axis = [turn[1], turn[2], turn[3]];
    let twice = scale(cross(axis, v), 2.0);
    add(add(v, scale(twice, turn[0])), cross(axis, twice))
}

/// One turn after another: `first`, then `then`.
pub fn combine(then: Quat, first: Quat) -> Quat {
    let (a, b) = (then, first);
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        length(sub(a, b)) < 1e-5
    }

    #[test]
    fn turns_a_quarter_around_the_upright() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let quarter = [half, 0.0, half, 0.0];
        assert!(close(rotate(quarter, [1.0, 0.0, 0.0]), [0.0, 0.0, -1.0]));
        // Two quarters are a half.
        let twice = combine(quarter, quarter);
        assert!(close(rotate(twice, [1.0, 0.0, 0.0]), [-1.0, 0.0, 0.0]));
    }
}
