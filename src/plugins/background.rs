use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
    window::{PrimaryWindow, WindowResized},
};

pub struct BackgroundPlugin;

impl Plugin for BackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<BackgroundMaterial>::default())
            .add_systems(Startup, setup_background)
            .add_systems(Update, update_background_size);
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct BackgroundMaterial {
    #[uniform(0)]
    resolution: Vec2,
    #[uniform(0)]
    time_offset: f32,
}

impl Material2d for BackgroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/background.wgsl".into()
    }
}

#[derive(Component)]
struct BackgroundMesh;

fn setup_background(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<BackgroundMaterial>>,
    window_q: Single<&Window, With<PrimaryWindow>>,
) {
    let window = *window_q;

    // Create a quad that fills the screen
    // We place it at Z = -100.0 so it is BEHIND everything
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::default())), // Unit square, we will scale it
        MeshMaterial2d(materials.add(BackgroundMaterial {
            resolution: Vec2::new(window.width(), window.height()),
            time_offset: 0.0,
        })),
        Transform::from_xyz(0.0, 0.0, -100.0).with_scale(Vec3::new(
            window.width(),
            window.height(),
            1.0,
        )),
        BackgroundMesh,
    ));
}

// Keep the background filling the screen if window resizes
fn update_background_size(
    mut events: MessageReader<WindowResized>,
    mut mesh_q: Query<(&mut Transform, &MeshMaterial2d<BackgroundMaterial>), With<BackgroundMesh>>,
    mut materials: ResMut<Assets<BackgroundMaterial>>,
) {
    for event in events.read() {
        for (mut transform, mat_handle) in mesh_q.iter_mut() {
            // 1. Resize Mesh
            transform.scale.x = event.width;
            transform.scale.y = event.height;

            // 2. Update Shader Resolution Uniform
            if let Some(material) = materials.get_mut(mat_handle) {
                material.resolution = Vec2::new(event.width, event.height);
            }
        }
    }
}
