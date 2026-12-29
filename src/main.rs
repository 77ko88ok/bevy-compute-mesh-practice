//！この例では、ハンドルを使用して空のメッシュを初期化する方法を示します。
//！レンダーワールドのみの使用法。そのバッファは次に、
//！CPUにデータを転送せずに GPU でシェーダーを計算します
//!
//！ `mesh_allocator` は、関連するスラブへの参照を取得するために使用されます。
//！関心のあるメッシュ データが含まれています。
//! スラブとは、Rustプログラミングにおいて、データを効率的に管理するためのプリアロケートされたストレージ。
//! https://docs.rs/slab/latest/slab/
//!
//！この例では、メッシュ生成の後に `GenerateMesh` コンポーネントは削除されません。

use bevy_compute_mesh_practice::*;

mod world;
use world::{
    setup,
};

mod render;
use render::{
    ComputeShaderMeshGeneratorPlugin,
    GenerateMesh,
};

// debug用
use bevy::remote::{http::RemoteHttpPlugin, RemotePlugin};

// debug用
#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
// expected one of "off", "error", "warn", "info", "debug", "trace", or a number 0-5
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use bevy::camera::ClearColor;


const SHADER_ASSET_PATH: &str = "shaders/compute_mesh.wesl";



fn main() {


    let mut app = App::new();

    // debug用
    #[cfg(feature = "debug")]
    app
    .add_plugins(
        DefaultPlugins.set(
            LogPlugin {
                filter: "wgpu=3, bevy_render=3, bevy_ecs=3".to_string(),
                ..Default::default()
            }
        ),
    )
    .add_plugins(EguiPlugin::default())
    .add_plugins(WorldInspectorPlugin::default());

    #[cfg(not(feature = "debug"))]
    app
    .add_plugins(DefaultPlugins);


    // 本実装
    app
    .add_plugins(RemotePlugin::default()) // for bevy-inspector
    .add_plugins(RemoteHttpPlugin::default()) //for bevy-inspector
    .add_plugins(
        (
            ComputeShaderMeshGeneratorPlugin,
            ExtractComponentPlugin::<GenerateMesh>::default(),

        )
    )
    .insert_resource(ClearColor(Color::BLACK))
    .add_systems(Startup, setup)
    .run();

}