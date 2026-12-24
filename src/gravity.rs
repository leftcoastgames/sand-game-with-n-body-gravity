//! gravity — the gravity field: a warm-started Poisson relaxation (plan B1)
//! Produces: GravityField — the fall vector (gx, gy) the matter layer samples each frame
//! Consumes: the matter layer (filled_indices plus per-atom mass) as the field's mass density

use crate::constants::{BORDER, FIELD_COEFF, FIELD_SCALE, HEIGHT, SAND_MASS, SOLVER_PASSES, WATER_MASS, WIDTH};

use crate::simulation::Atom;

/// The gravity field: a quarter-resolution potential, warm-started, with cached fall vectors
pub struct GravityField {
    w: usize,
    h: usize,
    phi: Vec<f32>,
    rho: Vec<f32>,
    gx: Vec<f32>,
    gy: Vec<f32>,
}

impl Default for GravityField {
    fn default() -> Self {
        Self::new()
    }
}

impl GravityField {
    /// Creates an empty field covering the play area at 1/FIELD_SCALE resolution
    pub fn new() -> Self {
        let w = ((WIDTH + FIELD_SCALE - 1) / FIELD_SCALE) as usize;
        let h = ((HEIGHT + FIELD_SCALE - 1) / FIELD_SCALE) as usize;
        let cells = w * h;
        GravityField {
            w,
            h,
            phi: vec![0.0; cells],
            rho: vec![0.0; cells],
            gx: vec![0.0; cells],
            gy: vec![0.0; cells],
        }
    }

    /// Rebuilds the density, relaxes the potential, and refreshes the cached fall vectors
    pub fn update(&mut self, simulation: &Vec<Atom>, filled_indices: &Vec<usize>) {
        self.rebuild_density(simulation, filled_indices);
        self.relax_potential();
        self.refresh_gradients();
    }

    /// Bilinearly interpolates the fall vector at play-area coordinates (x, y)
    pub fn sample(&self, x: u32, y: u32) -> (f32, f32) {
        let fx = x as f32 / FIELD_SCALE as f32;
        let fy = y as f32 / FIELD_SCALE as f32;
        let x0 = (fx as usize).min(self.w - 1);
        let y0 = (fy as usize).min(self.h - 1);
        let x1 = (x0 + 1).min(self.w - 1);
        let y1 = (y0 + 1).min(self.h - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;

        let i00 = y0 * self.w + x0;
        let i10 = y0 * self.w + x1;
        let i01 = y1 * self.w + x0;
        let i11 = y1 * self.w + x1;

        let gx = (self.gx[i00] * (1.0 - tx) + self.gx[i10] * tx) * (1.0 - ty)
            + (self.gx[i01] * (1.0 - tx) + self.gx[i11] * tx) * ty;
        let gy = (self.gy[i00] * (1.0 - tx) + self.gy[i10] * tx) * (1.0 - ty)
            + (self.gy[i01] * (1.0 - tx) + self.gy[i11] * tx) * ty;

        (gx, gy)
    }

    // accumulates each filled cell's mass into the field cell containing it
    fn rebuild_density(&mut self, simulation: &Vec<Atom>, filled_indices: &Vec<usize>) {
        self.rho.fill(0.0);

        let stride = (WIDTH + BORDER * 2) as usize;
        for &sim_index in filled_indices {
            let x = (sim_index % stride) as u32 - BORDER;
            let y = (sim_index / stride) as u32 - BORDER;
            let c = (y / FIELD_SCALE) as usize * self.w + (x / FIELD_SCALE) as usize;
            self.rho[c] += mass_of(simulation[sim_index]);
        }
    }

    // runs SOLVER_PASSES red-black Gauss-Seidel sweeps with Dirichlet walls (edge phi = 0)
    fn relax_potential(&mut self) {
        let source = FIELD_COEFF / 4.0;

        for _pass in 0..SOLVER_PASSES {
            for parity in 0..2 {
                for y in 0..self.h {
                    for x in 0..self.w {
                        if (x + y) % 2 != parity {
                            continue;
                        }

                        let c = y * self.w + x;
                        let north = if y > 0 { self.phi[c - self.w] } else { 0.0 };
                        let south = if y + 1 < self.h { self.phi[c + self.w] } else { 0.0 };
                        let west = if x > 0 { self.phi[c - 1] } else { 0.0 };
                        let east = if x + 1 < self.w { self.phi[c + 1] } else { 0.0 };
                        self.phi[c] = (north + south + west + east) / 4.0 - source * self.rho[c];
                    }
                }
            }
        }
    }

    // central differences of the potential, converted to play-area cell units
    fn refresh_gradients(&mut self) {
        let inv_two_h = 1.0 / (2.0 * FIELD_SCALE as f32);

        for y in 0..self.h {
            for x in 0..self.w {
                let c = y * self.w + x;
                let west = if x > 0 { self.phi[c - 1] } else { 0.0 };
                let east = if x + 1 < self.w { self.phi[c + 1] } else { 0.0 };
                let north = if y > 0 { self.phi[c - self.w] } else { 0.0 };
                let south = if y + 1 < self.h { self.phi[c + self.w] } else { 0.0 };

                // the fall vector is minus the potential gradient, in screen coords (y grows south)
                self.gx[c] = (west - east) * inv_two_h;
                self.gy[c] = (north - south) * inv_two_h;
            }
        }
    }
}

// mass an atom contributes to the field (matter pulls; empty and void do not)
fn mass_of(atom: Atom) -> f32 {
    match atom {
        Atom::Sand => SAND_MASS,
        Atom::Water | Atom::EastWater | Atom::WestWater => WATER_MASS,
        _ => 0.0,
    }
}

/// Converts a continuous fall vector into its best-fit octant plus a fuzziness measure
pub fn vector_to_octant(gx: f32, gy: f32) -> (u8, f32) {
    let angle = gy.atan2(gx);

    // steps in 45-degree units, -4..=4, with 2 pointing south (screen coords, y grows south)
    let steps = angle * (4.0 / std::f32::consts::PI);
    let nearest = steps.round();

    // the matter layer's octant codes: 0=south, 1=southwest, ..., 7=southeast
    let octant = (nearest as i32 - 2).rem_euclid(8) as u8;

    // fuzz: 0.0 dead-on an octant center, 1.0 halfway between two octants
    let fuzz = ((steps - nearest).abs() * 2.0).min(1.0);
    (octant, fuzz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utilities::get_sim_index;

    // builds an empty matter grid plus one solid block of sand
    fn sand_block(x0: u32, y0: u32, w: u32, h: u32) -> (Vec<Atom>, Vec<usize>) {
        let cells = ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize;
        let mut simulation = vec![Atom::Empty; cells];
        let mut filled_indices = Vec::new();
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let index = get_sim_index(x, y);
                simulation[index] = Atom::Sand;
                filled_indices.push(index);
            }
        }
        (simulation, filled_indices)
    }

    // builds an empty matter grid plus two equal sand blocks
    fn two_clumps() -> (Vec<Atom>, Vec<usize>) {
        let cells = ((WIDTH + BORDER * 2) * (HEIGHT + BORDER * 2)) as usize;
        let mut simulation = vec![Atom::Empty; cells];
        let mut filled_indices = Vec::new();
        for (x0, y0) in [(200, 255), (510, 255)] {
            for y in y0..y0 + 40 {
                for x in x0..x0 + 40 {
                    let index = get_sim_index(x, y);
                    simulation[index] = Atom::Sand;
                    filled_indices.push(index);
                }
            }
        }
        (simulation, filled_indices)
    }

    // magnitude of the sampled pull at play-area coordinates
    fn magnitude_at(field: &GravityField, x: u32, y: u32) -> f32 {
        let (gx, gy) = field.sample(x, y);
        (gx * gx + gy * gy).sqrt()
    }

    #[test]
    fn field_covers_the_play_area_at_quarter_resolution() {
        let field = GravityField::new();
        assert_eq!(field.w, 188);
        assert_eq!(field.h, 138);
        assert_eq!(field.phi.len(), 188 * 138);
    }

    #[test]
    fn a_central_mass_pulls_every_surrounding_point_inward() {
        let (simulation, filled_indices) = sand_block(340, 240, 70, 70);
        let mut field = GravityField::new();
        field.update(&simulation, &filled_indices);

        let samples = [
            (375, 215), (375, 335), (315, 275), (435, 275),
            (315, 215), (435, 215), (315, 335), (435, 335),
        ];
        for (x, y) in samples {
            let (gx, gy) = field.sample(x, y);
            let to_center_x = 375.0 - x as f32;
            let to_center_y = 275.0 - y as f32;
            assert!(
                gx * to_center_x + gy * to_center_y > 0.0,
                "pull at ({x},{y}) points away from the mass"
            );
        }
    }

    #[test]
    fn the_pull_decays_with_distance() {
        let (simulation, filled_indices) = sand_block(340, 240, 70, 70);
        let mut field = GravityField::new();
        field.update(&simulation, &filled_indices);

        let near = magnitude_at(&field, 375, 320);
        let far = magnitude_at(&field, 375, 475);
        assert!(near > far, "near pull {near} should beat far pull {far}");
    }

    #[test]
    fn two_equal_masses_null_out_at_the_midpoint() {
        let (simulation, filled_indices) = two_clumps();
        let mut field = GravityField::new();
        field.update(&simulation, &filled_indices);

        let (mx, my) = field.sample(375, 275);
        let mid = (mx * mx + my * my).sqrt();
        let left_surface = magnitude_at(&field, 245, 275);
        assert!(
            mid < left_surface * 0.2,
            "midpoint pull {mid} should be weak next to surface pull {left_surface}"
        );

        let (gx, _) = field.sample(300, 275);
        assert!(gx < 0.0, "the pull at (300,275) should lean west toward the nearer clump");
        let (gx, _) = field.sample(450, 275);
        assert!(gx > 0.0, "the pull at (450,275) should lean east toward the nearer clump");
    }

    #[test]
    fn removing_all_mass_decays_the_field() {
        let (simulation, filled_indices) = sand_block(340, 240, 70, 70);
        let mut field = GravityField::new();
        field.update(&simulation, &filled_indices);
        let before = magnitude_at(&field, 375, 320);

        let empty = Vec::new();
        let blank = vec![Atom::Empty; simulation.len()];
        for _ in 0..3 {
            field.update(&blank, &empty);
        }
        let after = magnitude_at(&field, 375, 320);
        assert!(
            after < before * 0.6,
            "the field should decay once the mass is gone (before {before}, after {after})"
        );
    }

    #[test]
    fn the_octant_encoding_matches_the_compass() {
        let cases = [
            ((0.0, 1.0), 0),   // south
            ((-1.0, 1.0), 1),  // southwest
            ((-1.0, 0.0), 2),  // west
            ((-1.0, -1.0), 3), // northwest
            ((0.0, -1.0), 4),  // north
            ((1.0, -1.0), 5),  // northeast
            ((1.0, 0.0), 6),   // east
            ((1.0, 1.0), 7),   // southeast
        ];
        for ((gx, gy), expected) in cases {
            let (octant, fuzz) = vector_to_octant(gx, gy);
            assert_eq!(octant, expected, "vector ({gx},{gy}) mapped to octant {octant}");
            assert!(fuzz < 0.01, "cardinal vector ({gx},{gy}) should have zero fuzz");
        }

        let (_octant, fuzz) = vector_to_octant(-0.4142, 1.0);
        assert!(fuzz > 0.9, "a vector halfway between south and southwest should be maximally fuzzy");
    }

    #[test]
    #[ignore]
    fn calibration_probe() {
        let (simulation, filled_indices) = sand_block(340, 240, 70, 70);
        let mut field = GravityField::new();
        field.update(&simulation, &filled_indices);
        let probe_points = [
            ("planet surface", 375, 320),
            ("just outside", 375, 350),
            ("mid range", 375, 400),
            ("far field", 375, 500),
        ];
        println!("--- cold start (1 update) ---");
        for (label, x, y) in probe_points {
            println!("{label}: {}", magnitude_at(&field, x, y));
        }
        for _ in 0..29 {
            field.update(&simulation, &filled_indices);
        }
        println!("--- warm start (30 updates) ---");
        for (label, x, y) in probe_points {
            println!("{label}: {}", magnitude_at(&field, x, y));
        }
    }
}
