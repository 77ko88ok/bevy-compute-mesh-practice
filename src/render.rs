use bevy_compute_mesh_practice::*;

//! この例に必要なすべてのシステムとレンダーノードを整理するためのプラグイン

struct ComputeShaderMeshGeneratorPlugin;

impl Plugin for ComputeShaderMeshGeneratorPlugin {

    fn build(&self, app: &mut App) {

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        .init_resource::<ChunksToProcess>()
        .add_systems(RenderStartup, init_compute_pipeline)
        .add_systems(Render, prepare_chunks)
        .add_systems(RenderGraph, compute_mesh.before(camera_driver));        

    }


    fn finish(&self, app: &mut App) {

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        .world_mut()
        .resource_mut::<MeshAllocatorSettings>()

        [Comment Translate] | Google

        // これにより、mesh allocator meshをコンピュートシェーダー内のストレージバッファーとして使用できる。
        // つまり、このメッシュスラブからコンピュートシェーダーを書くことができる。
        .extract_buffer_usages = BufferUsages::STORAGE;

    }

}


// レンダーワールド
// 地形やボクセルなどでチャンク生成するのが本来の使用法
#[derive(Resource, Default)]
struct ChanksToProcess(Vec<AssetId<Mesh>>);

// つづき