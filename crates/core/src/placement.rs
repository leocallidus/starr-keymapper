use crate::msg;
use crate::{
    geometry::{Canvas, FULL, Point, Reference},
    profile::{Geometry, Profile},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Handle {
    Movement,
    Quick,
    Attack,
    Origin,
    TopLeft,
    BottomRight,
}

impl Handle {
    pub const MARKERS: [Self; 4] = [Self::Movement, Self::Quick, Self::Attack, Self::Origin];
    pub const CORNERS: [Self; 2] = [Self::TopLeft, Self::BottomRight];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub geometry: Geometry,
    pub reference: Reference,
    pub full: bool,
}

impl Placement {
    pub fn new(mut geometry: Geometry, display: [u32; 2], full: bool) -> Result<Self, String> {
        Self::validate_geometry(&geometry)?;
        let crop = geometry
            .reference
            .filter(|reference| !full && reference.canvas(display).is_some())
            .map_or(FULL, |reference| reference.crop);
        let reference = Reference { display, crop };
        geometry.reference = None;
        let mut placement = Self {
            geometry,
            reference,
            full,
        };
        placement.update_geometry(reference)?;
        Ok(placement)
    }

    fn validate_geometry(geometry: &Geometry) -> Result<(), String> {
        Profile {
            geometry: geometry.clone(),
            ..Profile::default()
        }
        .validate()
    }

    fn update_geometry(&mut self, reference: Reference) -> Result<(), String> {
        let Some(canvas) = reference.canvas(reference.display) else {
            return Err(msg::LANDSCAPE.get().into());
        };
        let mut geometry = self.geometry.clone();
        let short = canvas.short();
        geometry.movement_center = bounded_center(
            geometry.movement_center,
            canvas,
            geometry.movement_radius * short,
        );
        geometry.attack_center = bounded_center(
            geometry.attack_center,
            canvas,
            geometry.attack_radius * short,
        );
        geometry.reference = Some(reference);
        Self::validate_geometry(&geometry)?;
        self.reference = reference;
        self.geometry = geometry;
        Ok(())
    }

    pub fn set_parameters(
        &mut self,
        movement: f64,
        attack: f64,
        sensitivity: f64,
    ) -> Result<(), String> {
        let mut geometry = self.geometry.clone();
        geometry.movement_radius = movement;
        geometry.attack_radius = attack;
        geometry.aim_sensitivity = sensitivity;
        Self::validate_geometry(&geometry)?;
        self.geometry = geometry;
        Ok(())
    }

    pub fn position(&self, handle: Handle) -> Point {
        let crop = self.reference.crop;
        let point = match handle {
            Handle::Movement => self.geometry.movement_center,
            Handle::Quick => self.geometry.quick_attack,
            Handle::Attack => self.geometry.attack_center,
            Handle::Origin => self.geometry.aim_origin,
            Handle::TopLeft => [0.0, 0.0],
            Handle::BottomRight => [1.0, 1.0],
        };
        crop.position(point)
    }

    pub fn move_handle(&mut self, handle: Handle, point: Point) -> bool {
        if !point.into_iter().all(f64::is_finite) {
            return false;
        }
        let crop = self.reference.crop;
        if Handle::CORNERS.contains(&handle) {
            if self.full {
                return false;
            }
            let point = point.map(|n| n.clamp(0.0, 1.0));
            let (origin, end) = if handle == Handle::TopLeft {
                (point, crop.position([1.0; 2]))
            } else {
                (crop.origin, point)
            };
            let size = [end[0] - origin[0], end[1] - origin[1]];
            if size.iter().any(|&axis| axis < 0.2) {
                return false;
            }
            let reference = Reference {
                crop: Canvas { origin, size },
                ..self.reference
            };
            return reference != self.reference && self.update_geometry(reference).is_ok();
        }
        let Some(canvas) = self.reference.canvas(self.reference.display) else {
            return false;
        };
        let relative = [
            (point[0] - crop.origin[0]) / crop.size[0],
            (point[1] - crop.origin[1]) / crop.size[1],
        ];
        let radius = match handle {
            Handle::Movement => self.geometry.movement_radius,
            Handle::Attack => self.geometry.attack_radius,
            _ => 0.0,
        };
        let value = bounded_center(relative, canvas, radius * canvas.short());
        let target = match handle {
            Handle::Movement => &mut self.geometry.movement_center,
            Handle::Quick => &mut self.geometry.quick_attack,
            Handle::Attack => &mut self.geometry.attack_center,
            Handle::Origin => &mut self.geometry.aim_origin,
            _ => unreachable!(),
        };
        if *target == value {
            return false;
        }
        *target = value;
        true
    }
}

fn bounded_center(point: Point, canvas: Canvas, radius: f64) -> Point {
    std::array::from_fn(|axis| {
        // Leave the last pixel inside the half-open canvas.
        let margin = ((radius + 1.0) / canvas.size[axis]).clamp(0.0, 0.5);
        point[axis].clamp(margin, 1.0 - margin)
    })
}
