use bevy::{
    input::mouse::{MouseMotion, MouseWheel},
    mesh::PrimitiveTopology,
    prelude::*,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (camera_orbit, camera_zoom))
        .run();
}

#[derive(Component)]
struct OrbitCamera {
    focus: Vec3,
    distance: f32,
    yaw: f32,
    pitch: f32,
}

#[derive(Component)]
struct TileObject {
    tile: day_nine::Tile,
    color: day_nine::TileColor,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut floor = std::fs::read_to_string("tiles.txt")
        .ok()
        .and_then(|tiles| tiles.parse::<day_nine::Floor>().ok())
        .expect("Failed to read tiles.txt");

    // Calculate proper bounding box
    let min_x = floor.iter().map(|tile| tile.x).min().unwrap() as f32;
    let max_x = floor.iter().map(|tile| tile.x).max().unwrap() as f32;
    let min_y = floor.iter().map(|tile| tile.y).min().unwrap() as f32;
    let max_y = floor.iter().map(|tile| tile.y).max().unwrap() as f32;

    let width = max_x - min_x;
    let height = max_y - min_y;
    let center_x = (min_x + max_x) / 2.0;
    let center_y = (min_y + max_y) / 2.0;
    let center_z = 0.0;
    let depth = 1.0;

    let mut green_tiles = std::collections::HashSet::<day_nine::Tile>::new();
    for each_red_tile in &*floor {
        for other_red_tile in &*floor {
            if each_red_tile == other_red_tile {
                continue;
            }
            if each_red_tile.x == other_red_tile.x {
                if each_red_tile.y < other_red_tile.y {
                    ((each_red_tile.y + 1)..other_red_tile.y).for_each(|y| {
                        green_tiles.insert(day_nine::Tile {
                            color: day_nine::TileColor::Green,
                            x: each_red_tile.x,
                            y,
                        });
                    });
                } else {
                    ((other_red_tile.y + 1)..each_red_tile.y).for_each(|y| {
                        green_tiles.insert(day_nine::Tile {
                            color: day_nine::TileColor::Green,
                            x: each_red_tile.x,
                            y,
                        });
                    });
                }
            }
            if each_red_tile.y == other_red_tile.y {
                if each_red_tile.x < other_red_tile.x {
                    ((each_red_tile.x + 1)..other_red_tile.x).for_each(|x| {
                        green_tiles.insert(day_nine::Tile {
                            color: day_nine::TileColor::Green,
                            x,
                            y: each_red_tile.y,
                        });
                    });
                } else {
                    ((other_red_tile.x + 1)..each_red_tile.x).for_each(|x| {
                        green_tiles.insert(day_nine::Tile {
                            color: day_nine::TileColor::Green,
                            x,
                            y: each_red_tile.y,
                        });
                    });
                }
            }
        }
    }
    let max_y = floor.iter().map(|tile| tile.y).max().unwrap();
    let min_y = floor.iter().map(|tile| tile.y).min().unwrap() + 1;

    for y in min_y..max_y {
        let Some(local_min_x) = floor
            .iter()
            .filter(|tile| tile.y == y)
            .map(|tile| tile.x)
            .min()
        else {
            continue;
        };
        let Some(local_max_x) = floor
            .iter()
            .filter(|tile| tile.y == y)
            .map(|tile| tile.x)
            .max()
        else {
            continue;
        };
        for x in local_min_x..local_max_x {
            green_tiles.insert(day_nine::Tile {
                color: day_nine::TileColor::Green,
                x,
                y,
            });
        }
    }
    let red_rectangle = materials.add(StandardMaterial {
        base_color: Color::Srgba(bevy::color::palettes::css::DARK_RED),
        unlit: true,
        ..default()
    });
    let green_rectangle = materials.add(StandardMaterial {
        base_color: Color::Srgba(bevy::color::palettes::css::DARK_GREEN),
        unlit: true,
        ..default()
    });
    let rectangle_mesh = meshes.add(Rectangle::new(500.0, 500.0));
    commands.spawn_batch(
        floor
            .clone()
            .iter()
            .map(|tile| {
                (
                    Mesh3d(rectangle_mesh.clone()),
                    MeshMaterial3d(red_rectangle.clone()),
                    Transform::from_xyz(tile.x as f32 - center_x, tile.y as f32 - center_y, 1.0),
                    TileObject {
                        tile: *tile,
                        color: day_nine::TileColor::Green,
                    },
                )
            })
            .collect::<Vec<_>>(),
    );

    commands.spawn_batch(
        green_tiles
            .iter()
            .map(|green_tile| {
                (
                    Mesh3d(rectangle_mesh.clone()),
                    MeshMaterial3d(green_rectangle.clone()),
                    Transform::from_xyz(
                        green_tile.x as f32 - center_x,
                        green_tile.y as f32 - center_y,
                        1.0,
                    ),
                    TileObject {
                        tile: *green_tile,
                        color: day_nine::TileColor::Green,
                    },
                )
            })
            .collect::<Vec<_>>(),
    );

    // Ambient light
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
        ..Default::default()
    });

    // Directional light
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            ..default()
        },
        Transform::from_xyz(1.0, 1.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Camera - positioned to view the entire bounding box
    let distance = (width.max(height).max(depth)) * 1.5;
    let focus = Vec3::new(0.0, 0.0, center_z); // Tiles are now centered at origin
    let yaw = std::f32::consts::PI / 4.0;
    let pitch = std::f32::consts::PI / 6.0;

    let camera_pos = focus
        + Vec3::new(
            distance * yaw.cos() * pitch.cos(),
            distance * pitch.sin(),
            distance * yaw.sin() * pitch.cos(),
        );

    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(camera_pos).looking_at(focus, Vec3::Y),
        OrbitCamera {
            focus,
            distance,
            yaw,
            pitch,
        },
    ));
}

fn camera_orbit(
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut motion_evr: MessageReader<MouseMotion>,
    mut query: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    if !mouse_button.pressed(MouseButton::Left) {
        motion_evr.clear();
        return;
    }

    let mut delta = Vec2::ZERO;
    for ev in motion_evr.read() {
        delta += ev.delta;
    }

    if delta.length_squared() < 0.001 {
        return;
    }

    for (mut orbit, mut transform) in query.iter_mut() {
        orbit.yaw -= delta.x * 0.003;
        orbit.pitch += delta.y * 0.003;
        orbit.pitch = orbit.pitch.clamp(
            -std::f32::consts::FRAC_PI_2 + 0.1,
            std::f32::consts::FRAC_PI_2 - 0.1,
        );

        let camera_pos = orbit.focus
            + Vec3::new(
                orbit.distance * orbit.yaw.cos() * orbit.pitch.cos(),
                orbit.distance * orbit.pitch.sin(),
                orbit.distance * orbit.yaw.sin() * orbit.pitch.cos(),
            );

        *transform = Transform::from_translation(camera_pos).looking_at(orbit.focus, Vec3::Y);
    }
}

fn camera_zoom(
    mut scroll_evr: MessageReader<MouseWheel>,
    mut query: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    let mut scroll_delta = 0.0;
    for ev in scroll_evr.read() {
        scroll_delta += ev.y;
    }

    if scroll_delta.abs() < 0.001 {
        return;
    }

    for (mut orbit, mut transform) in query.iter_mut() {
        orbit.distance -= scroll_delta * orbit.distance * 0.1;
        orbit.distance = orbit.distance.max(100.0);

        let camera_pos = orbit.focus
            + Vec3::new(
                orbit.distance * orbit.yaw.cos() * orbit.pitch.cos(),
                orbit.distance * orbit.pitch.sin(),
                orbit.distance * orbit.yaw.sin() * orbit.pitch.cos(),
            );

        *transform = Transform::from_translation(camera_pos).looking_at(orbit.focus, Vec3::Y);
    }
}

fn create_wireframe_box(width: f32, height: f32, depth: f32) -> Mesh {
    let half_w = width / 2.0;
    let half_h = height / 2.0;
    let half_d = depth / 2.0;

    let vertices = vec![
        // Bottom face
        [-half_w, -half_h, -half_d],
        [half_w, -half_h, -half_d],
        [half_w, -half_h, -half_d],
        [half_w, -half_h, half_d],
        [half_w, -half_h, half_d],
        [-half_w, -half_h, half_d],
        [-half_w, -half_h, half_d],
        [-half_w, -half_h, -half_d],
        // Top face
        [-half_w, half_h, -half_d],
        [half_w, half_h, -half_d],
        [half_w, half_h, -half_d],
        [half_w, half_h, half_d],
        [half_w, half_h, half_d],
        [-half_w, half_h, half_d],
        [-half_w, half_h, half_d],
        [-half_w, half_h, -half_d],
        // Vertical edges
        [-half_w, -half_h, -half_d],
        [-half_w, half_h, -half_d],
        [half_w, -half_h, -half_d],
        [half_w, half_h, -half_d],
        [half_w, -half_h, half_d],
        [half_w, half_h, half_d],
        [-half_w, -half_h, half_d],
        [-half_w, half_h, half_d],
    ];

    Mesh::new(PrimitiveTopology::LineList, Default::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
}

fn create_line_mesh(start: Vec3, end: Vec3) -> Mesh {
    let vertices = vec![[start.x, start.y, start.z], [end.x, end.y, end.z]];

    Mesh::new(PrimitiveTopology::LineList, Default::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
}
