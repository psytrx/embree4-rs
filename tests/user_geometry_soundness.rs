use embree4_rs::{
    geometry::{UserGeometry, UserGeometryImpl},
    Device, Scene, SceneOptions,
};
use embree4_sys::{RTCRay, RTCRayHit};

/// A user geometry with an owned, non-`Copy` field. Embree callbacks must
/// borrow the geometry data: copying it out of the user pointer would drop
/// the clone at the end of the callback and free memory Embree still owns.
struct NamedSphere {
    name: String,
    center: (f32, f32, f32),
    radius: f32,
}

impl UserGeometryImpl for NamedSphere {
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
        _ctx: &embree4_sys::RTCRayQueryContext,
        ray_hit: &mut RTCRayHit,
    ) {
        assert_eq!(self.name, "sphere");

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
    }
}

#[test]
fn user_geometry_with_owned_data_survives_intersection() {
    let device = Device::try_new(None).unwrap();
    let scene = Scene::try_new(device, SceneOptions::default()).unwrap();
    let sphere = NamedSphere {
        name: String::from("sphere"),
        center: (0.0, 0.0, 5.0),
        radius: 1.0,
    };
    let geometry = UserGeometry::try_new(&scene.device, &sphere).unwrap();
    scene.attach_geometry(&geometry).unwrap();
    let scene = scene.commit().unwrap();

    for _ in 0..100 {
        let ray = RTCRay {
            org_z: 0.0,
            dir_z: 1.0,
            ..Default::default()
        };
        let hit = scene.intersect_1(ray, None).unwrap();
        assert!(hit.is_some());
    }
}
