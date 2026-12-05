use embree4_rs::{
    geometry::{TriangleMeshGeometry, UserGeometry, UserGeometryImpl},
    Device, Scene, SceneOptions,
};
use embree4_sys::{RTCRay, RTCRayHit, RTC_INVALID_GEOMETRY_ID};

type QuadVertices = [(f32, f32, f32); 4];
type QuadIndices = [(u32, u32, u32); 2];

fn quad() -> (QuadVertices, QuadIndices) {
    (
        [
            (-1.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 1.0, 0.0),
            (-1.0, 1.0, 0.0),
        ],
        [(0, 1, 2), (2, 3, 0)],
    )
}

fn ray(org: (f32, f32, f32), dir: (f32, f32, f32)) -> RTCRay {
    RTCRay {
        org_x: org.0,
        org_y: org.1,
        org_z: org.2,
        dir_x: dir.0,
        dir_y: dir.1,
        dir_z: dir.2,
        ..Default::default()
    }
}

#[test]
fn triangle_mesh_hits_and_misses() {
    let device = Device::try_new(None).unwrap();
    let scene = Scene::try_new(device, SceneOptions::default()).unwrap();
    let (vertices, indices) = quad();
    let mesh = TriangleMeshGeometry::try_new(&scene.device, &vertices, &indices).unwrap();
    assert_eq!(scene.attach_geometry(&mesh).unwrap(), 0);
    let scene = scene.commit().unwrap();

    let hit = scene
        .intersect_1(ray((-0.5, 0.5, -1.0), (0.0, 0.0, 1.0)), None)
        .unwrap()
        .expect("center ray must hit the quad");
    assert_eq!(hit.hit.geomID, 0);
    assert_eq!(hit.hit.primID, 1);
    assert!((hit.ray.tfar - 1.0).abs() < 1e-6);

    let miss = scene
        .intersect_1(ray((2.0, 2.0, -1.0), (0.0, 0.0, 1.0)), None)
        .unwrap();
    assert!(miss.is_none());
}

#[test]
fn scene_bounds_cover_geometry() {
    let device = Device::try_new(None).unwrap();
    let scene = Scene::try_new(device, SceneOptions::default()).unwrap();
    let (vertices, indices) = quad();
    let mesh = TriangleMeshGeometry::try_new(&scene.device, &vertices, &indices).unwrap();
    scene.attach_geometry(&mesh).unwrap();
    let scene = scene.commit().unwrap();

    let b = scene.bounds().unwrap();
    assert_eq!((b.lower_x, b.lower_y, b.lower_z), (-1.0, -1.0, 0.0));
    assert_eq!((b.upper_x, b.upper_y, b.upper_z), (1.0, 1.0, 0.0));
}

#[test]
fn user_geometry_hits_and_misses() {
    let device = Device::try_new(None).unwrap();
    let scene = Scene::try_new(device, SceneOptions::default()).unwrap();
    let sphere = Sphere {
        center: (0.0, 0.0, 5.0),
        radius: 1.0,
        inst_prim: None,
    };
    let geom = UserGeometry::try_new(&scene.device, &sphere).unwrap();
    assert_eq!(scene.attach_geometry(&geom).unwrap(), 0);
    let scene = scene.commit().unwrap();

    let hit = scene
        .intersect_1(ray((0.0, 0.0, 0.0), (0.0, 0.0, 1.0)), None)
        .unwrap()
        .expect("ray through the sphere center must hit");
    assert_eq!(hit.hit.geomID, 0);
    assert_eq!(hit.hit.primID, 0);
    assert!((hit.ray.tfar - 4.0).abs() < 1e-6, "tfar = {}", hit.ray.tfar);
    assert_eq!(hit.hit.instID, [RTC_INVALID_GEOMETRY_ID]);
    assert_eq!(hit.hit.instPrimID, [RTC_INVALID_GEOMETRY_ID]);

    let miss = scene
        .intersect_1(ray((5.0, 0.0, 0.0), (0.0, 0.0, 1.0)), None)
        .unwrap();
    assert!(miss.is_none());
}

#[test]
fn user_geometry_hit_carries_instance_prim_id() {
    const INST_PRIM: u32 = 42;

    let device = Device::try_new(None).unwrap();
    let scene = Scene::try_new(device, SceneOptions::default()).unwrap();
    let sphere = Sphere {
        center: (0.0, 0.0, 5.0),
        radius: 1.0,
        inst_prim: Some(INST_PRIM),
    };
    let geom = UserGeometry::try_new(&scene.device, &sphere).unwrap();
    scene.attach_geometry(&geom).unwrap();
    let scene = scene.commit().unwrap();

    let hit = scene
        .intersect_1(ray((0.0, 0.0, 0.0), (0.0, 0.0, 1.0)), None)
        .unwrap()
        .expect("ray must hit");
    assert_eq!(hit.hit.instPrimID, [INST_PRIM]);
}

#[test]
fn committed_scene_is_sync() {
    let device = Device::try_new(None).unwrap();
    let scene = Scene::try_new(device, SceneOptions::default()).unwrap();
    let (vertices, indices) = quad();
    let mesh = TriangleMeshGeometry::try_new(&scene.device, &vertices, &indices).unwrap();
    scene.attach_geometry(&mesh).unwrap();
    let scene = scene.commit().unwrap();

    let hits: Vec<bool> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    (0..1000)
                        .map(|_| {
                            scene
                                .intersect_1(ray((-0.5, 0.5, -1.0), (0.0, 0.0, 1.0)), None)
                                .unwrap()
                                .is_some()
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert_eq!(hits.len(), 4000);
    assert!(hits.iter().all(|h| *h));
}

struct Sphere {
    center: (f32, f32, f32),
    radius: f32,
    inst_prim: Option<u32>,
}

impl UserGeometryImpl for Sphere {
    fn bounds(&self) -> embree4_sys::RTCBounds {
        embree4_sys::RTCBounds {
            lower_x: self.center.0 - self.radius,
            lower_y: self.center.1 - self.radius,
            lower_z: self.center.2 - self.radius,
            align0: Default::default(),
            upper_x: self.center.0 + self.radius,
            upper_y: self.center.1 + self.radius,
            upper_z: self.center.2 + self.radius,
            align1: Default::default(),
        }
    }

    fn intersect(
        &self,
        geom_id: u32,
        prim_id: u32,
        ctx: &embree4_sys::RTCRayQueryContext,
        ray_hit: &mut RTCRayHit,
    ) {
        let o = (ray_hit.ray.org_x, ray_hit.ray.org_y, ray_hit.ray.org_z);
        let d = (ray_hit.ray.dir_x, ray_hit.ray.dir_y, ray_hit.ray.dir_z);
        let oc = (
            o.0 - self.center.0,
            o.1 - self.center.1,
            o.2 - self.center.2,
        );
        let a = d.0 * d.0 + d.1 * d.1 + d.2 * d.2;
        let b = 2.0 * (oc.0 * d.0 + oc.1 * d.1 + oc.2 * d.2);
        let c = oc.0 * oc.0 + oc.1 * oc.1 + oc.2 * oc.2 - self.radius * self.radius;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return;
        }
        ray_hit.ray.tfar = (-b - disc.sqrt()) / (2.0 * a);
        ray_hit.hit.geomID = geom_id;
        ray_hit.hit.primID = prim_id;
        ray_hit.hit.instID = ctx.instID;
        ray_hit.hit.instPrimID = self.inst_prim.map_or(ctx.instPrimID, |id| [id]);
    }
}
