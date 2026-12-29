use bevy_compute_mesh_practice::*;

// コンピュートシェーダーで満たされる空メッシュをハンドルする
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct GenerateMesh(Handle<Mesh>);

pub fn setup(

    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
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

        let mut mesh = Mesh::new(

            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,

        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.; 3]; 50])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.; 3]; 50])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.; 2]; 50])
        .with_inserted_indices(Indices::U32(vec![0; 50]));

        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;

        mesh

    };

    let handle = meshes.add(empty_mesh);

    // メッシュハンドル2つのusersをスポーンさせる
    // 通常通りメッシュハンドルが動くことを示すために`GenerateMesh` を挿入だけする
    commands.spawn(
        (
            GenerateMesh(handle.clone()),

            Mesh3d(handle.clone()),

            MeshMaterial3d(materials.add(
                StandardMaterial {
                    base_color: RED_400.into(),
                    ..default()
                }
            )),

            Transform::from_xyz(-2.5, 1.5, 0.),

        )
    );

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
    );

    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
        )
    );

}