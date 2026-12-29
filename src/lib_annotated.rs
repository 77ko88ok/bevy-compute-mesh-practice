// lib_annotated.rs
// made by Nemotron 3.5 super VL
//
// Bevy 0.20 対応。クレートのルートモジュール（lib.rs）を注釈付きで解説したファイルです。
//
// このファイルは `src/lib.rs` と同じ階層に配置します。元のファイルを直接編集せず、
// 学習・比較用の参考実装として保持します。
//
// ============================================================================

// `std::ops::Not` トレイトを再エクスポート。
// `processed.contains(&id).not()` のように、bool に対して `.not()` メソッドを
// 呼び出すために使用されます（render.rs の prepare_chunks 内で使用）。
pub use std::ops::Not;

// bevy クレートから、このプロジェクトで使用する主要なアイテムを一括して再エクスポートします。
// `use bevy_compute_mesh_practice::*;` でワールド側・レンダー側のモジュールから
// これらのアイテムにアクセスできるようになります。
pub use bevy::{
    // メッシュの GPU 用途を指定する列挙型。RENDER_WORLD はレンダーワールド専用。
    asset::RenderAssetUsages,

    // テイルウィンドカラーパレット。赤（RED_400）と空色（SKY_400）をメッシュのマテリアル色に使用。
    color::palettes::tailwind::{
        RED_400,
        SKY_400,
    },

    // カメラドライバーシステムが定義されているスケジュール。
    // render.rs で `compute_mesh.before(camera_driver)` と指定する際に使用。
    core_pipeline::schedule::camera_driver,

    // メッシュのプリミティブトポロジ（三角形リストなど）とインデックス形式。
    mesh::Indices,

    // プラットフォーム共通のコレクション型。HashSet は bevy::platform::collections::HashSet として
    // 利用可能（bevy_ecs 内で re-export されている）。
    platform::collections::HashSet,

    // Bevy の主要エントリーポイント（App, Commands, Res, ResMut, Component, Resource, Plugin など）。
    // 世界側の setup 関数やレンダー側の各システムで広く使用される。
    prelude::*,

    render::{
        // コンポーネント抽出に関するトレイトとプラグイン。
        // ExtractComponent: コンポーネントを抽出可能にするトレイト。
        // ExtractComponentPlugin: 抽出を自動化するプラグイン。
        extract_component::{
            ExtractComponent,
            ExtractComponentPlugin,
        },
        // メッシュアロケータ。GPU 側のメッシュバッファスラブを管理。
        mesh::allocator::{
            MeshAllocator,
            MeshAllocatorSettings,
        },
        // レンダーリソースに関する型。バインドグループレイアウト、ストレージバッファ、
        // ユニフォームバッファ、パイプライン記述子など。
        render_resource::{
            binding_types::{
                storage_buffer,
                uniform_buffer,
            },
            *, // BindGroupLayoutDescriptor, BindGroupLayoutEntries, ComputePipelineDescriptor,
               // BindGroupEntries, UniformBuffer, BufferUsages などを一括インポート。
        },
        // レンダーコンテキスト、レンダーグラフ、レンダーキュー。
        // compute_mesh システムで RenderContext, RenderQueue を使用。
        renderer::{
            RenderContext,
            RenderGraph,
            RenderQueue,
        },
        // レンダースケジュールとレンダーアプリ（サブアプリ）。
        Render,
        RenderApp,
        RenderStartup,

    },
};

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `RenderAssetUsages::RENDER_WORLD` (bevy::asset): メッシュアセットがレンダーワールド専用
//   であることを示す。コンピュートシェーダーから直接書き込むメッシュに必須。
// - `MeshAllocator` / `MeshAllocatorSettings` (bevy_render::mesh::allocator):
//   GPU 側のメッシュバッファ（スラブ）を管理。`MeshAllocatorSettings::extra_buffer_usages`
//   に `BufferUsages::STORAGE` を設定することで、コンピュートシェーダーから
//   ストレージバッファとしてアクセス可能になる。
// - `ExtractComponent` / `ExtractComponentPlugin` (bevy_render::extract_component):
//   メインワールドのコンポーネントをレンダーワールドへ抽出。Bevy 0.20 では
//   `#[extract_app(RenderApp)]` で抽出先を指定する。
// - `BindGroupLayoutDescriptor` / `BindGroupLayoutEntries` (bevy_render::render_resource):
//   コンピュートシェーダーのバインドグループレイアウトを記述。
// - `UniformBuffer` / `storage_buffer` / `uniform_buffer`:
//   シェーダーにデータを渡すためのバッファ型とバインディングタイプ。
// - `RenderContext` / `RenderQueue` (bevy_render::renderer):
//   GPU コマンドエンコーダとレンダーキュー。compute_mesh システムで使用。
// - `RenderApp` / `RenderStartup` / `Render` (bevy_render):
//   レンダーワールド（サブアプリ）およびそのスケジュール。コンピュートパイプライン
//   初期化は RenderStartup、毎フレーム処理は Render スケジュールで実行。
//
// ============================================================================
