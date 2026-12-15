//! Colisiones simples del gimnasio.
//!
//! Cada maquina registra un rectangulo en el plano XZ. El sistema de
//! movimiento del jugador usa estos datos para deslizarse alrededor de los
//! equipos en lugar de atravesarlos, manteniendo el recorrido libre por los
//! pasillos.

use bevy::prelude::*;

/// Obstaculo rectangular en el plano XZ.
#[derive(Clone, Copy, Debug)]
pub struct GymObstacle {
    pub center: Vec2,
    pub half_size: Vec2,
}

/// Lista de obstaculos registrados al construir el gimnasio.
#[derive(Resource, Default)]
pub struct GymObstacles {
    pub items: Vec<GymObstacle>,
}

impl GymObstacles {
    pub fn add_box(&mut self, center: Vec2, half_size: Vec2) {
        self.items.push(GymObstacle { center, half_size });
    }

    /// Devuelve una posicion corregida para un circulo de radio `radius`.
    pub fn resolve(&self, position: Vec3, radius: f32) -> Vec3 {
        let mut result = position;
        // Dos pasadas mejoran el resultado cuando dos cajas se tocan.
        for _ in 0..2 {
            for obstacle in &self.items {
                let dx = result.x - obstacle.center.x;
                let dz = result.z - obstacle.center.y;
                let overlap_x = obstacle.half_size.x + radius - dx.abs();
                let overlap_z = obstacle.half_size.y + radius - dz.abs();

                if overlap_x <= 0.0 || overlap_z <= 0.0 {
                    continue;
                }

                if overlap_x < overlap_z {
                    result.x += if dx >= 0.0 { overlap_x } else { -overlap_x };
                } else {
                    result.z += if dz >= 0.0 { overlap_z } else { -overlap_z };
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_pushes_player_outside_rectangular_equipment() {
        let mut obstacles = GymObstacles::default();
        obstacles.add_box(Vec2::new(2.0, 1.0), Vec2::new(0.5, 0.4));

        let resolved = obstacles.resolve(Vec3::new(2.1, 0.0, 1.0), 0.3);
        assert!(resolved.x >= 2.8 || resolved.x <= 1.2 || resolved.z >= 1.7 || resolved.z <= 0.3);
    }

    #[test]
    fn resolve_keeps_player_position_when_there_is_no_overlap() {
        let obstacles = GymObstacles::default();
        let position = Vec3::new(-1.5, 0.0, 0.0);
        assert_eq!(obstacles.resolve(position, 0.3), position);
    }
}
