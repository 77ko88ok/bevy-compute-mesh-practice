// world_annotated.rs
// made by Nemotron 3.5 super VL
//
// Bevy 0.20 対応。compute_mesh 例のワールド側（メインワールド）システムを注釈付きで解説したファイルです。
//
// このファイルは `src/world.rs` と同じ階層に配置します。元のファイルを直接編集せず、
// 学習・比較用の参考実装として保持します。
//
// ============================================================================

use bevy_compute_mesh_practice::*;

use crate::render::GenerateMesh;

// ============================================================================
// setup 関数
//
// メインワールドの `Startup` スケジュールで実行され、シーンの初期セットアップを行います。
// 空メッシュを作成し、コンピュートシェーダーで後から埋めるための準備を整え、
// エンティティをスポーンします。
// ============================================================================
pub fn setup(

    mut commands: Commands,
    // メッシュアセットを管理するリソース。空メッシュを追加し、Handle<Mesh> を取得する。
    mut meshes: ResMut<Assets<Mesh>>,
    // マテリアルアセットを管理するリソース。StandardMaterial を追加し、ハンドルを取得する。
    mut materials: ResMut<Assets<StandardMaterial>>,

) {

    // 本当に空のメッシュを Mesh3d で使用するとエラーが発生します
    // そこで、コンピューティング シェーダーが出力したいデータになるようにデータを設定します。
    // Bevy Cuboid メッシュを実装して直接取得した 36 個のインデックスと 24 個の頂点を使用。
    //
    // ここでは各属性に 50 スポットを割り当てます。
    // とても大事なことは、ここで割り当てられたデータ量がコンピュートシェーダーで実装しようとするデータ量よりも大きい（またはちょうど同じ）であることである。
    // データ量によって、mesh_allocatorから取得するバッファーの大きさも定義される。
    // つまり、コンピュートシェーダーで使えるバッファーの大きさになる。
    //
    // コンピュートシェーダーの書き込み中にすべてのスペースが必要ないことが判明した場合、
    // 残りのデータに NaN を書き込むことができます。

    let empty_mesh = {

        // Mesh::new でプリミティブトポロジとレンダーアセット用途を指定。
        // RenderAssetUsages::RENDER_WORLD は、このメッシュがレンダーワールド専用であることを示し、
        // コンピュートシェーダーから GPU 側で直接書き込み可能になります（Bevy 0.20）。
        let mut mesh = Mesh::new(

            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,

        )
        // 頂点位置属性を 50 個（[0.0, 0.0, 0.0] の 50 要素）で初期化。
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.; 3]; 50])
        // 法線属性を 50 個で初期化。
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.; 3]; 50])
        // UV0 属性を 50 個（2D）で初期化。
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.; 2]; 50])
        // インデックスを U32 形式で 50 個（0）で初期化。
        .with_inserted_indices(Indices::U32(vec![0; 50]));

        // メッシュのアセット用途を明示的に RENDER_WORLD に設定（Mesh::new で既に指定済みだが、念のため）。
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;

        mesh

    };

    // メッシュをアセットサーバーに登録し、Handle<Mesh> を取得。
    // このハンドルを複数のエンティティで共有でき、1 つのエンティティにだけ
    // GenerateMesh コンポーネントを付けることで「コンピュートシェーダーで埋めるメッシュ」と
    // 「そのまま描画するメッシュ」を区別できます。
    let handle = meshes.add(empty_mesh);

    // メッシュハンドル2つのusersをスポーンさせる
    // 通常通りメッシュハンドルが動くことを示すために`GenerateMesh` を挿入だけする
    commands.spawn(
        (
            // GenerateMesh コンポーネント。このコンポーネントが付いたエンティティのメッシュが、
            // レンダー側の prepare_chunks → compute_mesh フローでコンピュートシェーダーにより埋められます。
            // Bevy 0.20 では #[extract_app(RenderApp)] が付いているため、
            // ExtractComponentPlugin によりレンダーワールドへ自動抽出されます。
            GenerateMesh(handle.clone()),

            // メッシュ描用コンポーネント。Mesh3d はメッシュをエンティティに紐付ける。
            Mesh3d(handle.clone()),

            // マテリアル。赤色（RED_400）の StandardMaterial。
            MeshMaterial3d(materials.add(
                StandardMaterial {
                    base_color: RED_400.into(),
                    ..default()
                }
            )),

            // 位置・回転・スケール。
            Transform::from_xyz(-2.5, 1.5, 0.),

        )
    );

    // 2 つ目のエンティティ：GenerateMesh を付けず、メッシュハンドルのみを使用。
    // コンピュートシェーダーで埋められることなく、通常通り描画されることを示す。
    commands.spawn(
        (
            Mesh3d(handle),

            MeshMaterial3d(materials.add(
                StandardMaterial {
                    base_color: SKY_400.into(),
                    ..default()
                }
            )),

            Transform::from_xyz(2.5, 1.5, 0.),
        )
    );

    // ほかのシーン
    // このメッシュは、シーン内にメッシュが 1 つの場合にのみ機能する Mesh_allocator オフセットを想定しないようにするために、特別にここで実装

    commands.spawn(
        (
            Mesh3d(meshes.add(
                Circle::new(4.0)
            )),

            MeshMaterial3d(materials.add(Color::WHITE)),

            Transform::from_rotation(
                Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)
            ),
        )
    );

    commands.spawn(
        (
            PointLight {
                shadow_maps_enabled: true,
                ..default()
            },

            Transform::from_xyz(4.0, 8.0, 4.0),
        )
    )

    // カメラ：シーンを撮影するための Camera3d。
    // Bevy のレンダーパイプラインでは、Camera3d を持つエンティティに対して
    // Core3d レンダーグラフが適用され、3D 描画が行われます。
    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
        )
    );

}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `Commands` (bevy::ecs::system): エンティティのスポーン、コンポーネント挿入、
//   リソース操作などをコマンドとしてバッファリングし、システム終了後に適用する。
// - `ResMut<Assets<Mesh>>` / `ResMut<Assets<StandardMaterial>>` (bevy::asset):
//   アセットストレージへの可変アクセス。`add()` で新しいアセットを登録し Handle を取得。
// - `Mesh::new(PrimitiveTopology, RenderAssetUsages)` (bevy::mesh::Mesh):
//   空メッシュを作成。`RenderAssetUsages::RENDER_WORLD` を指定すると
//   レンダーワールド専用メッシュとなり、コンピュートシェーダーから直接書き込み可能。
// - `with_inserted_attribute` / `with_inserted_indices` (bevy::mesh::Mesh):
//   メッシュに頂点属性（位置、法線、UV）とインデックスを挿入。
// - `GenerateMesh(Handle<Mesh>)` (crate::render::GenerateMesh):
//   この例で定義したコンポーネント。Bevy 0.20 では `#[extract_app(RenderApp)]` により
//   メインワールドからレンダーワールドへ自動抽出される。
// - `Mesh3d` (bevy::prelude): エンティティにメッシュを紐付けるコンポーネント。
// - `MeshMaterial3d` (bevy::prelude): エンティティにマテリアルを紐付けるコンポーネント。
// - `Transform` (bevy::prelude): 位置・回転・スケール。
// - `Camera3d` (bevy::prelude): 3D カメラコンポーネント。Core3d レンダーグラフを暗黙的に適用。
// - `Circle::new` (bevy::math::primitives / bevy_shape): 2D 円のプリミティブ。
//   Bevy 0.20 では `bevy_shape` が `bevy_math` から分離されたが、prelude 経由で
//   変更なく利用可能（bevy 0.20 移行ガイド参照）。
// - `Startup` スケジュール: アプリ起動時に 1 回だけ実行される。シーン初期化に最適。
//
// ============================================================================
