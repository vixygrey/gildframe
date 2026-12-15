//! Affine transforms and axis-aligned bounding boxes, enough to size shapes on the canvas.

use svgtypes::Transform;

/// An affine transform, `[a c e; b d f; 0 0 1]`, as SVG writes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Affine {
    pub const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        e: 0.0,
        f: 0.0,
    };

    pub fn translate(x: f64, y: f64) -> Self {
        Self {
            e: x,
            f: y,
            ..Self::IDENTITY
        }
    }

    /// This transform, then `inner` inside it: points go through `inner` first.
    pub fn then(self, inner: Self) -> Self {
        Self {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            e: self.a * inner.e + self.c * inner.f + self.e,
            f: self.b * inner.e + self.d * inner.f + self.f,
        }
    }

    pub fn apply(self, (x, y): (f64, f64)) -> (f64, f64) {
        (
            self.a * x + self.c * y + self.e,
            self.b * x + self.d * y + self.f,
        )
    }
}

impl From<Transform> for Affine {
    fn from(t: Transform) -> Self {
        Self {
            a: t.a,
            b: t.b,
            c: t.c,
            d: t.d,
            e: t.e,
            f: t.f,
        }
    }
}

/// An axis-aligned box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    min: (f64, f64),
    max: (f64, f64),
}

impl Bounds {
    /// The smallest box holding every point, or `None` for no points.
    pub fn of(points: impl IntoIterator<Item = (f64, f64)>) -> Option<Self> {
        let mut points = points.into_iter();
        let first = points.next()?;
        Some(points.fold(
            Self {
                min: first,
                max: first,
            },
            |b, (x, y)| Self {
                min: (b.min.0.min(x), b.min.1.min(y)),
                max: (b.max.0.max(x), b.max.1.max(y)),
            },
        ))
    }

    /// This box's corners through `transform`, boxed again.
    pub fn transformed(self, transform: Affine) -> Self {
        let corners = [
            self.min,
            (self.max.0, self.min.1),
            self.max,
            (self.min.0, self.max.1),
        ];
        let [first, rest @ ..] = corners.map(|p| transform.apply(p));
        rest.into_iter().fold(
            Self {
                min: first,
                max: first,
            },
            |b, (x, y)| Self {
                min: (b.min.0.min(x), b.min.1.min(y)),
                max: (b.max.0.max(x), b.max.1.max(y)),
            },
        )
    }

    pub fn area(self) -> f64 {
        (self.max.0 - self.min.0) * (self.max.1 - self.min.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_compose_inner_first() {
        let scale = Affine::from(Transform::new(2.0, 0.0, 0.0, 2.0, 0.0, 0.0));
        let moved = Affine::translate(10.0, 0.0).then(scale);
        assert_eq!(moved.apply((1.0, 1.0)), (12.0, 2.0));
    }

    #[test]
    fn a_rotated_square_boxes_larger() {
        let square = Bounds::of([(0.0, 0.0), (10.0, 10.0)]).expect("points");
        let quarter_turn = std::f64::consts::FRAC_PI_4;
        let rotate = Affine::from(Transform::new(
            quarter_turn.cos(),
            quarter_turn.sin(),
            -quarter_turn.sin(),
            quarter_turn.cos(),
            0.0,
            0.0,
        ));
        let area = square.transformed(rotate).area();
        assert!((area - 200.0).abs() < 1e-6, "area {area}");
    }
}
