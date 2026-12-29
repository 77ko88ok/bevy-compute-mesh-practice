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

// ============================================================================
// main_annotated.rs
// made by Nemotron 3.5 super VL
//
// Bevy 0.20 対応。compute_mesh 例のエントリーポイントを注釈付きで解説したファイルです。
//
// このファイルは `src/main.rs` と同じ階層に配置します。元のファイルを直接編集せず、
// 学習・比較用の参考実装として保持します。
//
// 実際にビルドに組み込む場合は、`src/main.rs` の中身をこのファイルに差し替えるか、
// あるいは `main.rs` からこのファイルの内容をコピーして使用してください。
//
// ============================================================================

use bevy_compute_mesh_practice::*;

// 各モジュールを宣言し、公開アイテムをインポートします。
mod world;
use world::{
    setup,
};

mod render;
use render::{
    ComputeShaderMeshGeneratorPlugin,
    GenerateMesh,
};

// debug用：Bevy Remote Protocol を使って外部インスペクターからワールドを監視・編集できます。
use bevy::remote::{http::RemoteHttpPlugin, RemotePlugin};

// debug用：機能フラグ "debug" が有効な場合のみログとインスペクターを有効化します。
#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
// expected one of "off", "error", "warn", "info", "debug", "trace", or a number 0-5
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use bevy::camera::ClearColor;

// コンピュートシェーダー用 WESL アセットパス。Bevy 0.20 ではシェーダーは WESL 形式（.wesl）。
const SHADER_ASSET_PATH: &str = "shaders/compute_mesh.wesl";


fn main() {

    let mut app = App::new();

    // debug用：ログフィルタを設定し、wgpu/bevy_render/bevy_ecs のログレベルを "3"（warn）に。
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
            // GenerateMesh コンポーネントをメインワールドからレンダーワールドへ抽出するプラグイン。
            // Bevy 0.20 では ExtractComponent はワールドを指定する必要があり、
            // GenerateMesh 構造体に #[extract_app(RenderApp)] アノテーションが付いているため、
            // ここで ExtractComponentPlugin::<GenerateMesh>::default() を登録します。
            ExtractComponentPlugin::<GenerateMesh>::default(),

        )
    )
    .insert_resource(ClearColor(Color::BLACK))
    .add_systems(Startup, setup)
    .run();

}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `App` (bevy::app): Bevy アプリケーションのエントリーポイント。プラグイン登録、
//   リソース挿入、システム登録、実行を行う。
// - `DefaultPlugins` (bevy::prelude): ウィンドウ、レンダー、UI、アセットなど
//   Bevy の標準プラグイン群をまとめて追加する。
// - `ExtractComponentPlugin::<T>::default()` (bevy_render::extract_component):
//   コンポーネント `T` をメインワールドからレンダーワールドへ抽出（抽出スケジュール用に
//   スナップショット化）するプラグイン。Bevy 0.20 では抽出先ワールドを
//   `#[extract_app(RenderApp)]` で指定する必要がある。
// - `ClearColor` (bevy::camera): ビューポートをクリアする際の背景色リソース。
// - `Startup` スケジュール (bevy::app): アプリ起動時に一度だけ実行されるスケジュール。
//   `setup` システムをここに登録し、シーン初期化を行う。
// - `RemotePlugin` / `RemoteHttpPlugin` (bevy_remote): Bevy Remote Protocol により、
//   外部ツール（bevy_inspector_egui など）からワールドをリモート監視・操作できる。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/main.rs` の内容をこのファイルの内容で置き換える（またはこのファイルを
//    `main.rs` としてコピーする）。
//
// 2. `src/world.rs`, `src/render.rs`, `src/lib.rs` もそれぞれ `_annotated` 版と
//    比較・差し替えて使用すること。
//
// 3. 元の `src/main.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
