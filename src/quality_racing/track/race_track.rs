use std::fmt;

use crate::{
    algebra::{
        self,
        vector::{Vector2, Vector3},
    },
    bots::center_drive::{self, speed_from_turn_radius},
    gui::{
        colors::{BLUE, GREEN, RED, ROAD_COLOR, WHITE, YELLOW},
        render_object::{Object2D, Object3D},
        Vertex,
    },
    quality_racing::track::{heightmap::HeightMap, polygon::Polygon, polygon_bezier},
};

pub struct RaceTrack {
    pub name: String,
    pub skeleton: Polygon,
    pub outer_wall: Polygon,
    pub inner_wall: Polygon,
    pub racing_line: Polygon,
    pub check_points: Vec<[Vector2; 2]>,
    pub inner_index_map: Vec<usize>,
    pub outer_index_map: Vec<usize>,
    pub curve_radius: Vec<f64>,
}

impl fmt::Debug for RaceTrack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RaceTrack")
            .field("name", &self.name)
            .finish()
    }
}

impl RaceTrack {
    pub fn get_hash(&self) -> u64 {
        self.skeleton.get_hash()
    }

    pub fn from_skeleton(skeleton: Polygon, track_width: f64, name: String) -> Self {
        let bezier_rs = polygon_bezier::polygon_to_quadratic_bezier(&skeleton.vertices);

        let (racing_line, radii) = polygon_bezier::bezier_to_polygon_dynamic(&bezier_rs, 20);

        let [inner_wall, outer_wall] = gen_walls_from_racing_line(&racing_line, track_width);

        assert!(
            inner_wall.len() == outer_wall.len(),
            "Inner and outer walls must have the same number of vertices"
        );

        let mut cps = Vec::new();
        for i in 0..inner_wall.len() {
            let p1 = inner_wall[i];
            let p2 = outer_wall[i];

            cps.push([p1, p2]);
        }

        return RaceTrack {
            inner_index_map: (0..inner_wall.len()).collect(),
            outer_index_map: (0..outer_wall.len()).collect(),
            name,
            outer_wall,
            skeleton,
            inner_wall,
            racing_line,
            check_points: cps,
            curve_radius: radii,
        };
    }

    pub fn gen_index_maps(&mut self) {
        let cps = &self.check_points;

        let mut inner_index_map = vec![0; cps.len()];
        let mut outer_index_map = vec![0; cps.len()];

        // println!("Inner wall length: {}, Outer wall length: {}", self.inner_wall.len(), self.outer_wall.len());

        for i in 0..cps.len() {
            let [p1, p2] = cps[i];

            for j in 0..self.inner_wall.len() {
                if self.inner_wall[j] == p1 {
                    inner_index_map[i] = j;
                    break;
                }
            }

            for j in 0..self.outer_wall.len() {
                if self.outer_wall[j] == p2 {
                    outer_index_map[i] = j;
                    break;
                }
            }
        }

        // println!("Inner index map: {:?}", inner_index_map);
        // println!("Outer index map: {:?}", outer_index_map);

        self.inner_index_map = inner_index_map;
        self.outer_index_map = outer_index_map;
    }

    pub fn get_wall_subsections(&self, start_cp_index: usize) -> [Vec<Vector2>; 2] {
        let mut inner_wall = Vec::new();
        let mut outer_wall = Vec::new();

        let min_index = self.inner_index_map[start_cp_index];
        let max_index = self.inner_index_map[(start_cp_index + 1) % self.check_points.len()];

        let mut index = min_index;
        while index != max_index {
            inner_wall.push(self.inner_wall.vertices[index]);
            index = (index + 1) % self.inner_wall.len();
        }

        inner_wall.push(self.inner_wall.vertices[max_index]);

        let min_index = self.outer_index_map[start_cp_index];
        let max_index = self.outer_index_map[(start_cp_index + 1) % self.check_points.len()];

        let mut index = min_index;
        while index != max_index {
            outer_wall.push(self.outer_wall.vertices[index]);
            index = (index + 1) % self.outer_wall.len();
        }

        outer_wall.push(self.outer_wall.vertices[max_index]);

        return [inner_wall, outer_wall];
    }

    pub fn get_wall_subsections_range(
        &self,
        start_cp_index: usize,
        range: usize,
    ) -> [Vec<Vector2>; 2] {
        let mut inner_wall = Vec::new();
        let mut outer_wall = Vec::new();

        let min_index = self.inner_index_map[start_cp_index];
        let max_index = self.inner_index_map[(start_cp_index + range) % self.check_points.len()];

        let mut index = min_index;
        while index != max_index {
            inner_wall.push(self.inner_wall.vertices[index]);
            index = (index + 1) % self.inner_wall.len();
        }

        inner_wall.push(self.inner_wall.vertices[max_index]);

        let min_index = self.outer_index_map[start_cp_index];
        let max_index = self.outer_index_map[(start_cp_index + range) % self.check_points.len()];

        let mut index = min_index;
        while index != max_index {
            outer_wall.push(self.outer_wall.vertices[index]);
            index = (index + 1) % self.outer_wall.len();
        }

        outer_wall.push(self.outer_wall.vertices[max_index]);

        return [inner_wall, outer_wall];
    }

    pub fn remove_intersecting_checkpoints(&mut self) -> usize {
        let mut intersects = vec![false; self.check_points.len()];

        for i in 0..self.check_points.len() {
            let [p1, p2] = self.check_points[i];
            for j in i + 1..self.check_points.len() {
                if i == j {
                    continue;
                }
                let [p3, p4] = self.check_points[j];
                if algebra::algorithms::line_line_intersection(p1, p2, p3, p4).is_some() {
                    intersects[i] = true;
                    intersects[j] = true;
                }
            }
        }

        let mut removed_count = 0;
        for i in (0..self.check_points.len()).rev() {
            if intersects[i] {
                removed_count += 1;
                self.check_points.remove(i);
                self.curve_radius.remove(i);
            }
        }

        return removed_count;
    }

    pub fn remove_not_connected_checkpoints(&mut self) -> usize {
        let pre_count = self.check_points.len();
        for i in (0..self.check_points.len()).rev() {
            let [p1, p2] = self.check_points[i];
            if self.inner_wall.vertices.contains(&p1) && self.outer_wall.vertices.contains(&p2) {
                continue;
            }

            self.check_points.remove(i);
            self.curve_radius.remove(i);
        }

        return pre_count - self.check_points.len();
    }

    pub fn remove_intersecting_walls(&mut self) -> Vec<Vector2> {
        let mut vertices = Vec::new();
        vertices.append(&mut self.outer_wall.remove_self_intersections());
        vertices.append(&mut self.inner_wall.remove_self_intersections());
        return vertices;
    }

    pub fn is_valid(&self) -> bool {
        if self.racing_line.has_self_intersections() {
            return false;
        }
        if self.outer_wall.has_self_intersections() {
            return false;
        }
        if self.inner_wall.has_self_intersections() {
            return false;
        }

        if self
            .racing_line
            .intersections_polygon(&self.outer_wall)
            .len()
            > 0
        {
            return false;
        }
        if self
            .racing_line
            .intersections_polygon(&self.inner_wall)
            .len()
            > 0
        {
            return false;
        }

        return true;
    }

    pub fn find_biggest_shortcut(&self) -> Option<(Vector2, Vector2, f64)> {
        let mut max_reduction = 0.0;
        let mut best_pair = None;

        let length = self.racing_line.path_length();

        for i in 0..self.racing_line.len() {
            for j in (i + 2)..self.racing_line.len() {
                //skip atleast one point on racing line

                let mut arc_length = 0.0;
                for x in i..j {
                    arc_length += (self.racing_line[x] - self.racing_line[x + 1]).length();
                }

                if arc_length > length / 2.0 {
                    arc_length = length - arc_length;
                }

                let cut_length = (self.racing_line[i] - self.racing_line[j]).length();

                let reduction = arc_length - cut_length;

                if reduction <= max_reduction {
                    continue;
                }

                let inters = self
                    .inner_wall
                    .intersections_line(self.racing_line[i], self.racing_line[j]);
                if inters.len() > 0 {
                    continue; //The shortcut intersects the inner wall
                }
                let inters = self
                    .outer_wall
                    .intersections_line(self.racing_line[i], self.racing_line[j]);
                if inters.len() > 0 {
                    continue; //The shortcut intersects the outer wall
                }
                let mut inters = Vec::new();
                for &[p1, p2] in &self.check_points {
                    if algebra::algorithms::line_line_intersection(
                        self.racing_line[i],
                        self.racing_line[j],
                        p1,
                        p2,
                    )
                    .is_some()
                    {
                        inters.push(true);
                    }
                }
                if inters.len() > 2 {
                    continue; //The shortcut intersects a checkpoint
                }

                max_reduction = reduction;
                best_pair = Some((self.racing_line[i], self.racing_line[j], max_reduction));
            }
        }

        return best_pair;
    }

    pub fn render_2d(&self) -> Vec<Object2D> {
        let mut list = Vec::new();

        for &[p1, p2] in self.check_points.iter().skip(1) {
            list.push(Object2D::Line {
                start: p1,
                end: p2,
                color: BLUE,
            });
        }
        list.push(Object2D::Line {
            start: self.check_points[0][0],
            end: self.check_points[0][1],
            color: YELLOW,
        });

        let sk_color = [0.9, 0.0, 1.0, 1.0];
        list.append(&mut self.skeleton.render(5.0, sk_color, sk_color));
        list.append(&mut self.outer_wall.render(0.0, WHITE, GREEN));
        list.append(&mut self.inner_wall.render(0.0, WHITE, RED));
        list.append(&mut self.racing_line.render(0.0, WHITE, WHITE));

        return list;
    }

    pub fn render_lines_3d(&self, triangulation: bool, skeleton: bool, walls: bool) -> Object3D {
        self.render_lines_3d_heightmap(triangulation, skeleton, walls, &HeightMap::flat_map())
    }

    pub fn render_lines_3d_heightmap(
        &self,
        triangulation: bool,
        skeleton: bool,
        walls: bool,
        height_map: &HeightMap,
    ) -> Object3D {
        let mut vertex_data = Vec::new();
        let mut index_data = Vec::new();

        if walls {
            self.inner_wall
                .add_line_data(RED, &mut vertex_data, &mut index_data);
            self.outer_wall
                .add_line_data(GREEN, &mut vertex_data, &mut index_data);
        }
        if skeleton {
            self.racing_line
                .add_line_data(WHITE, &mut vertex_data, &mut index_data);

            let target_speeds =
                center_drive::estimate_speeds(&self.curve_radius, &self.get_cp_center());

            Polygon::new(self.get_cp_center()).add_line_data_heights(
                WHITE,
                &mut vertex_data,
                &mut index_data,
                &target_speeds,
            );
        }

        for i in 1..self.check_points.len() {
            let [p1, p2] = self.check_points[i];
            index_data.push((vertex_data.len()) as u32);
            index_data.push((vertex_data.len() + 1) as u32);
            vertex_data.push(Vertex::new([p1.x() as f32, p1.y() as f32, 0.0], BLUE));
            vertex_data.push(Vertex::new([p2.x() as f32, p2.y() as f32, 0.0], BLUE));
        }

        let points: [Vector3; 4] = [
            self.check_points[0][0].into(),
            self.check_points[0][1].into(),
            self.check_points[0][1].into() + Vector3::new(0.0, 0.0, 2.0),
            self.check_points[0][0].into() + Vector3::new(0.0, 0.0, 2.0),
        ];

        for i in 0..points.len() {
            let v1 = points[i];
            let v2 = points[(i + 1) % points.len()];

            index_data.push((vertex_data.len()) as u32);
            vertex_data.push(Vertex::new(v1.to_array_f32(), YELLOW));
            index_data.push((vertex_data.len()) as u32);
            vertex_data.push(Vertex::new(v2.to_array_f32(), YELLOW));
        }

        for i in 0..vertex_data.len() {
            vertex_data[i].a_pos[2] += 0.01; // Raise the vertices slightly above the ground
        }

        for i in 0..vertex_data.len() {
            let x = vertex_data[i].a_pos[0];
            let y = vertex_data[i].a_pos[1];
            vertex_data[i].a_pos[2] += height_map.evaluate(Vector2::new(x as f64, y as f64)) as f32;
        }

        if !triangulation {
            return Object3D::new(vertex_data, index_data, gfx::Primitive::LineList);
        }

        for i in (0..self.check_points.len()).step_by(1) {
            let [p1, p2] = self.check_points[i];
            let [p3, p4] = self.check_points[(i + 1) % self.check_points.len()];

            let mut poly_vert = Vec::new();
            poly_vert.append(&mut self.inner_wall.find_enclosed_points(p1, p3));

            let mut outer_points = self.outer_wall.find_enclosed_points(p2, p4);
            outer_points.reverse();
            poly_vert.append(&mut outer_points);

            let triangles = Polygon::new(poly_vert).triangulate();
            // triangles.clear();

            for triangle in triangles {
                let v1 = triangle[0];
                let v2 = triangle[1];
                let v3 = triangle[2];

                let base_index = vertex_data.len() as u32;

                vertex_data.push(Vertex::new([v1.x() as f32, v1.y() as f32, 0.01], YELLOW));
                vertex_data.push(Vertex::new([v2.x() as f32, v2.y() as f32, 0.01], YELLOW));
                vertex_data.push(Vertex::new([v3.x() as f32, v3.y() as f32, 0.01], YELLOW));

                index_data.push(base_index);
                index_data.push(base_index + 1);

                index_data.push(base_index);
                index_data.push(base_index + 2);

                index_data.push(base_index + 1);
                index_data.push(base_index + 2);
            }
        }

        return Object3D::new(vertex_data, index_data, gfx::Primitive::LineList);
    }

    pub fn get_cp_center(&self) -> Vec<Vector2> {
        self.check_points
            .iter()
            .map(|&[x, y]| (x + y) / 2.0)
            .collect()
    }
    pub fn render_floor(&self) -> Object3D {
        self.render_floor_heightmap(&HeightMap::flat_map())
    }

    pub fn render_floor_heightmap(&self, height_map: &HeightMap) -> Object3D {
        let mut vertex_data = Vec::new();
        let mut index_data = Vec::new();

        for i in (0..self.check_points.len()).step_by(1) {
            let [p1, p2] = self.check_points[i];
            let [p3, p4] = self.check_points[(i + 1) % self.check_points.len()];

            let mut poly_vert = Vec::new();
            poly_vert.append(&mut self.inner_wall.find_enclosed_points(p1, p3));

            let mut outer_points = self.outer_wall.find_enclosed_points(p2, p4);
            outer_points.reverse();
            poly_vert.append(&mut outer_points);

            let triangles = Polygon::new(poly_vert).triangulate();

            for triangle in triangles {
                let v1 = triangle[0];
                let v2 = triangle[1];
                let v3 = triangle[2];

                let base_index = vertex_data.len() as u32;

                vertex_data.push(Vertex::new(
                    [v1.x() as f32, v1.y() as f32, height_map.evaluate(v1) as f32],
                    ROAD_COLOR,
                ));
                vertex_data.push(Vertex::new(
                    [v2.x() as f32, v2.y() as f32, height_map.evaluate(v2) as f32],
                    ROAD_COLOR,
                ));
                vertex_data.push(Vertex::new(
                    [v3.x() as f32, v3.y() as f32, height_map.evaluate(v3) as f32],
                    ROAD_COLOR,
                ));

                index_data.push(base_index);
                index_data.push(base_index + 1);
                index_data.push(base_index + 2);
            }
        }

        for [e1, e2] in self.inner_wall.get_lines() {
            let perp = (e2 - e1).perp_left();

            let normal: Vector3 = perp.into().normalized();

            let v1: Vector3 = e1.vector3(height_map.evaluate(e1));
            let v2: Vector3 = e2.vector3(height_map.evaluate(e2));

            let v3 = v1 + Vector3::new(0.0, 0.0, 0.2);
            let v4 = v2 + Vector3::new(0.0, 0.0, 0.2);

            let base_index = vertex_data.len() as u32;
            vertex_data.push(Vertex::new_with_normal(
                v1.to_array_f32(),
                RED,
                normal.to_array_f32(),
            ));
            vertex_data.push(Vertex::new_with_normal(
                v2.to_array_f32(),
                RED,
                normal.to_array_f32(),
            ));
            vertex_data.push(Vertex::new_with_normal(
                v3.to_array_f32(),
                RED,
                normal.to_array_f32(),
            ));
            vertex_data.push(Vertex::new_with_normal(
                v4.to_array_f32(),
                RED,
                normal.to_array_f32(),
            ));

            index_data.push(base_index);
            index_data.push(base_index + 1);
            index_data.push(base_index + 2);

            index_data.push(base_index + 1);
            index_data.push(base_index + 3);
            index_data.push(base_index + 2);
        }

        for [e1, e2] in self.outer_wall.get_lines() {
            let perp = (e2 - e1).perp_left();
            let normal: Vector3 = perp.into().normalized();

            let v1: Vector3 = e1.vector3(height_map.evaluate(e1));
            let v2: Vector3 = e2.vector3(height_map.evaluate(e2));

            let v3 = v1 + Vector3::new(0.0, 0.0, 0.2);
            let v4 = v2 + Vector3::new(0.0, 0.0, 0.2);

            let base_index = vertex_data.len() as u32;
            vertex_data.push(Vertex::new_with_normal(
                v1.to_array_f32(),
                GREEN,
                normal.to_array_f32(),
            ));
            vertex_data.push(Vertex::new_with_normal(
                v2.to_array_f32(),
                GREEN,
                normal.to_array_f32(),
            ));
            vertex_data.push(Vertex::new_with_normal(
                v3.to_array_f32(),
                GREEN,
                normal.to_array_f32(),
            ));
            vertex_data.push(Vertex::new_with_normal(
                v4.to_array_f32(),
                GREEN,
                normal.to_array_f32(),
            ));

            index_data.push(base_index);
            index_data.push(base_index + 1);
            index_data.push(base_index + 2);

            index_data.push(base_index + 1);
            index_data.push(base_index + 3);
            index_data.push(base_index + 2);
        }

        return Object3D::new(vertex_data, index_data, gfx::Primitive::TriangleList);
    }
}

//Helper functions
pub fn gen_walls_from_racing_line(poly: &Polygon, track_width: f64) -> [Polygon; 2] {
    let mut walls = [Vec::new(), Vec::new()];

    for (p0, p1, p2) in poly.get_triples() {
        let angle1 = (p0 - p1).angle();
        let angle2 = (p2 - p1).angle();

        let avg_angle = (angle1 + angle2) / 2.0;

        let angle_wall = Vector2::from_angle(avg_angle) * (track_width / 2.0);
        let perp_left = (p1 - p0).perp_left();

        let inside_point = p1 + angle_wall;
        let outside_point = p1 - angle_wall;

        if angle_wall.dot(perp_left) < 0.0 {
            // If the inside point is on the wrong side, swap them
            walls[0].push(outside_point);
            walls[1].push(inside_point);
        } else {
            // Otherwise, keep the order
            walls[0].push(inside_point);
            walls[1].push(outside_point);
        }
    }

    let [w1, w2] = walls;
    return [Polygon::new(w1), Polygon::new(w2)];
}
