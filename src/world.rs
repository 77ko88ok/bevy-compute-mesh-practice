use bevy_compute_mesh_practice::*;

// コンピュートシェーダーで満たされる空メッシュをハンドルする
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
strucet GenerateMesh(Hanndle<Mesh>);

fn setup(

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

        

    }

}