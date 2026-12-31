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

use bevy::camera::ClearColor;

mod world;
use world::{
    setup,
};

mod render;
use render::{
    ComputeShaderMeshGeneratorPlugin,
    GenerateMesh,
};

//**** debug用 ****

//use bevy::remote::{http::RemoteHttpPlugin, RemotePlugin};
use bevy::log::{
    LogPlugin,
}; // expected one of "off", "error", "warn", "info", "debug", "trace", or a number 0-5

// bevy_debug_view
//use bevygraph::BevyGraphPlugin;

// **** debug用 ****



const SHADER_ASSET_PATH: &str = "shaders/compute_mesh.wesl";


fn main() {


    let mut app = App::new();

    // debug用
    //app
    //.add_plugins(
    //    DefaultPlugins.set(
    //        LogPlugin {
    //            filter: "wgpu=3, bevy_render=3, bevy_ecs=3".to_string(),
    //            ..Default::default()
    //        }
    //    ),
    //);
    // RemotePlugin
    //app
    //.add_plugins(RemotePlugin::default()) // for bevy-inspector
    //.add_plugins(RemoteHttpPlugin::default()); //for bevy-inspector



    // DefaultPlugins
    //app.add_plugins(DefaultPlugins);


    // bevy_mod_debugdump
    // disable LogPlugin so that you can pipe the output directly into `dot -Tsvg`
    app.add_plugins(DefaultPlugins.build().disable::<LogPlugin>()); 

    

    // 本実装
    app
    .add_plugins(
        (
            ComputeShaderMeshGeneratorPlugin,
            ExtractComponentPlugin::<GenerateMesh>::default(),

        )
    )
    .insert_resource(ClearColor(Color::BLACK))
    .add_systems(Startup, setup);

    
    //bevy_mod_debugdump
    // 例: cargo run -- dump-schedule RenderGraph -o render_graph.dot
    //     cargo run -- dump-schedule Core3d -o core3d.dot
    //     cargo run -- dump-schedule renderapp::Core3d -o core3d.dot
    app.add_plugins(bevy_mod_debugdump::CommandLineArgs);
    //let dot = bevy_mod_debugdump::schedule_graph_dot_sub_app(
    //    &mut app,
    //    bevy::render::RenderApp,
    //    bevy::render::RenderGraph,
    //    &bevy_mod_debugdump::schedule_graph::Settings::default(),
    //);


    // bevy_debug_view
    //app.add_plugins(BevyGraphPlugin::default());
    
    app.run();
    

   
}


// render graph dump
//fn dump_render_schedule(app: &mut App) {
//    let dot = schedule_graph_dot(app, bevy::render::Render, &Settings::default());
//    dot
//}