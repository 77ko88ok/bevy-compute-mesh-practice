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

fn prepare_chunks(

    meshes_to_generate: Query<&GenerateMesh>,

    mut chuncks: ResMut<ChunksToProcess>,

    pipeline_cache: Res<PipelineCache>,

    pipeline: Res<ComputePipeline>,

    mut processed: Local<HashSet<AssetId<Mesh>>>,

    // `processed`は`HashSet`で、処理された`AssetId`を含む。
    // 処理された`AssetId`を除くために、使用する
    // それぞれの`GeneratedMesh`によって、メッシュを毎フレーム呼び出すのではなく、
    // コンピュートシェーダーでメッシュ生成を処理する

) {
    if pipeline_cache.get_compute_pipeline(pipeline.pipeline).is_some() {

        // Handle<Mesh>からAssetIdを取得
        // 後にmesh_allocatorから関連バッファーを取得するのに使う

        let chunk_data: Vec<AssetId<Mesh>> 
            = meshes_to_generate.iter().filter_map(
                |gmesh| {
                    let id = gmesh.0.id();
                    processed.contains(&id).not().then_some(id)
                }
            )
            .collect();

        // メッシュをキャッシュ
        for id in &chunk_data {
            processed.insert(*id);
        }

        chunks.0 = chunk_data;

    }

}


#[derive(Resource)]
struct ComputePipeline {
    layout: BindGroupLayoutDescriptor,
    pipeline: CachedComputePipelineId,
}

fn init_compute_pipeline(
    // つづき
)

