//! Persistent authoring data. Never serialize a runtime ECS world into these files.
pub mod storage;

use serde::{Deserialize, Serialize};
use serde_json::{value::RawValue, Value};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, String>;
pub type Extras = BTreeMap<String, Value>;
pub const VERSION: u32 = 1;
pub const PROJECT_FILE: &str = "project.rockport.json";
pub const TRANSFORM: &str = "rockport.transform";
pub const VISUAL: &str = "rockport.static_visual";
pub const PROP: &str = "nfsmw.prop";
pub const MARKER: &str = "rockport.marker";
pub const POLYLINE: &str = "rockport.polyline";
pub const SPAWN: &str = "rockport.player_spawn";
pub const COLLIDER: &str = "rockport.static_collider";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Component {
    pub version: u32,
    pub data: Box<RawValue>,
    #[serde(flatten)]
    pub extra: Extras,
}
impl Component {
    pub fn new(data: Value) -> Self {
        Self {
            version: 1,
            data: RawValue::from_string(data.to_string()).expect("JSON value"),
            extra: Extras::new(),
        }
    }
    pub fn value(&self) -> Result<Value> {
        serde_json::from_str(self.data.get()).map_err(|e| e.to_string())
    }
    /// Patch one known field, preserving other (including future) fields.
    pub fn set_field(&mut self, name: &str, value: Value) -> Result<()> {
        if self.version != 1 {
            return Err("unsupported component version".into());
        }
        let mut data = self.value()?;
        data.as_object_mut()
            .ok_or("component payload is not an object")?
            .insert(name.into(), value);
        self.data = RawValue::from_string(data.to_string()).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entity {
    pub id: Uuid,
    pub name: String,
    pub components: BTreeMap<String, Component>,
    #[serde(flatten)]
    pub extra: Extras,
}
impl Entity {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            components: BTreeMap::new(),
            extra: Extras::new(),
        }
    }
    pub fn position(&self) -> [f32; 3] {
        self.components
            .get(TRANSFORM)
            .or_else(|| self.components.get(SPAWN))
            .and_then(|c| c.value().ok())
            .and_then(|v| serde_json::from_value(v.get("position")?.clone()).ok())
            .unwrap_or([0.; 3])
    }
    pub fn duplicate(&self) -> Result<Self> {
        let mut copy = self.clone();
        copy.id = Uuid::new_v4();
        copy.name.push_str(" copy");
        if let Some(route) = copy.components.get_mut(POLYLINE) {
            if route.version != 1 {
                return Err("cannot duplicate unsupported route version safely".into());
            }
            let mut value = route.value()?;
            if let Some(points) = value.get_mut("points").and_then(Value::as_array_mut) {
                for point in points {
                    point["id"] = Value::String(Uuid::new_v4().to_string());
                }
            }
            route.data = RawValue::from_string(value.to_string()).map_err(|e| e.to_string())?;
        }
        Ok(copy)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayerRef {
    pub id: Uuid,
    pub path: String,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub version: u32,
    pub id: Uuid,
    pub world_profile: String,
    pub layers: Vec<LayerRef>,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayerDocument {
    pub version: u32,
    pub id: Uuid,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub include_in_play: bool,
    pub entities: Vec<Entity>,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub project: ProjectDocument,
    pub layers: BTreeMap<Uuid, LayerDocument>,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            project: ProjectDocument {
                version: VERSION,
                id: Uuid::new_v4(),
                world_profile: "nfsmw-pc-l2ra".into(),
                layers: Vec::new(),
                extra: Extras::new(),
            },
            layers: BTreeMap::new(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SceneKind {
    Rockport,
    PropTestingGrounds,
    TrafficTestingGrounds,
    PursuitTestingGrounds,
    RaceTestingGrounds,
}

impl SceneKind {
    pub const ALL: [Self; 5] = [
        Self::Rockport, Self::PropTestingGrounds, Self::TrafficTestingGrounds, Self::PursuitTestingGrounds,
        Self::RaceTestingGrounds,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Rockport => "Rockport",
            Self::PropTestingGrounds => "Prop Testing Grounds",
            Self::TrafficTestingGrounds => "Traffic Testing Grounds",
            Self::PursuitTestingGrounds => "Pursuit Testing Grounds",
            Self::RaceTestingGrounds => "Race Testing Grounds",
        }
    }

    pub fn profile(self) -> &'static str {
        match self {
            Self::Rockport => "nfsmw-pc-l2ra",
            Self::PropTestingGrounds => "prop-testing-grounds",
            Self::TrafficTestingGrounds => "traffic-testing-grounds",
            Self::PursuitTestingGrounds => "pursuit-testing-grounds",
            Self::RaceTestingGrounds => "race-testing-grounds",
        }
    }
}

impl Document {
    pub fn scene_kind(&self) -> Option<SceneKind> {
        SceneKind::ALL
            .into_iter()
            .find(|kind| kind.profile() == self.project.world_profile)
    }
    pub fn add_layer(&mut self, name: impl Into<String>) -> Uuid {
        let id = Uuid::new_v4();
        self.project.layers.push(LayerRef {
            id,
            path: format!("layers/{id}.layer.json"),
            extra: Extras::new(),
        });
        self.layers.insert(
            id,
            LayerDocument {
                version: VERSION,
                id,
                name: name.into(),
                visible: true,
                locked: false,
                include_in_play: true,
                entities: Vec::new(),
                extra: Extras::new(),
            },
        );
        id
    }
    pub fn editable_layer(&mut self, id: Uuid) -> Result<&mut LayerDocument> {
        let layer = self.layers.get_mut(&id).ok_or("layer absent")?;
        if layer.locked {
            return Err("layer is locked".into());
        }
        Ok(layer)
    }
    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("document serialization")
    }
    pub fn validate(&self) -> Result<()> {
        if self.project.version != VERSION {
            return Err("unsupported project schema; read-only".into());
        }
        let mut ids = HashSet::from([self.project.id]);
        let mut paths = HashSet::new();
        for reference in &self.project.layers {
            if !ids.insert(reference.id) {
                return Err("duplicate identity".into());
            }
            let expected = format!("layers/{}.layer.json", reference.id);
            if reference.path != expected || !paths.insert(reference.path.to_lowercase()) {
                return Err("invalid or duplicate layer path".into());
            }
            let layer = self
                .layers
                .get(&reference.id)
                .ok_or("referenced layer absent")?;
            if layer.id != reference.id || layer.version != VERSION {
                return Err("layer identity/schema mismatch".into());
            }
            for entity in &layer.entities {
                if !ids.insert(entity.id) {
                    return Err("duplicate entity identity".into());
                }
                for (kind, component) in &entity.components {
                    if component.version != 1 {
                        continue;
                    }
                    if [TRANSFORM, SPAWN, POLYLINE, VISUAL, PROP].contains(&kind.as_str()) {
                        let value = component.value()?;
                        if !value.is_object() {
                            return Err(format!("{kind}: expected object"));
                        }
                        let vector = |v: &Value, n: usize| {
                            v.as_array().is_some_and(|a| {
                                a.len() == n
                                    && a.iter().all(|x| {
                                        x.as_f64().is_some_and(|f| {
                                            f.is_finite() && (f as f32).is_finite()
                                        })
                                    })
                            })
                        };
                        if [TRANSFORM, SPAWN].contains(&kind.as_str())
                            && !vector(&value["position"], 3)
                        {
                            return Err(format!("{kind}: invalid position"));
                        }
                        if kind == TRANSFORM {
                            if !vector(&value["rotation"], 4) {
                                return Err("invalid rotation quaternion".into());
                            }
                            let length = value["rotation"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|v| v.as_f64().unwrap().powi(2))
                                .sum::<f64>();
                            if (length - 1.).abs() > 0.001 {
                                return Err("rotation quaternion must be normalized".into());
                            }
                        }
                        if kind == SPAWN
                            && !value["yaw"]
                                .as_f64()
                                .is_some_and(|v| v.is_finite() && (v as f32).is_finite())
                        {
                            return Err("invalid spawn yaw".into());
                        }
                        if (kind == VISUAL || kind == PROP) && value["asset"].as_str().is_none() {
                            return Err("visual asset reference absent".into());
                        }
                        if kind == POLYLINE {
                            let points = value["points"].as_array().ok_or("route points absent")?;
                            if points.iter().any(|p| !vector(&p["position"], 3)) {
                                return Err("invalid route point position".into());
                            }
                        }
                    }
                }
                if let Some(route) = entity.components.get(POLYLINE).filter(|c| c.version == 1) {
                    let value = route.value()?;
                    let points = value
                        .get("points")
                        .and_then(Value::as_array)
                        .ok_or("route points absent")?;
                    for point in points {
                        let id = point
                            .get("id")
                            .and_then(Value::as_str)
                            .ok_or("point identity absent")?
                            .parse::<Uuid>()
                            .map_err(|e| e.to_string())?;
                        if !ids.insert(id) {
                            return Err("duplicate point identity".into());
                        }
                    }
                }
            }
        }
        if self.layers.len() != self.project.layers.len() {
            return Err("unreferenced layers in memory".into());
        }
        Ok(())
    }
    pub fn play_diagnostics(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        if let Err(error) = self.validate() {
            out.push(Diagnostic::error("document.invalid", None, error));
            return out;
        }
        if self.scene_kind().is_none() {
            out.push(Diagnostic::error(
                "world.unsupported",
                None,
                "World profile is not supported".into(),
            ));
        }
        let mut spawns = 0;
        for layer in self.layers.values().filter(|l| l.include_in_play) {
            for entity in &layer.entities {
                for (kind, component) in &entity.components {
                    if component.version != 1
                        || ![TRANSFORM, VISUAL, PROP, MARKER, POLYLINE, SPAWN, COLLIDER]
                            .contains(&kind.as_str())
                    {
                        out.push(Diagnostic::error(
                            "component.unsupported",
                            Some(entity.id),
                            kind.clone(),
                        ));
                    } else if kind == COLLIDER {
                        out.push(Diagnostic { code: "collider.not_implemented".into(), severity: Severity::Acknowledgement, entity: Some(entity.id), message: "Static collider has no execution support; this object will not collide".into() });
                    } else if kind == SPAWN {
                        spawns += 1;
                    }
                }
            }
        }
        if spawns > 1 {
            out.push(Diagnostic::error(
                "spawn.multiple",
                None,
                "More than one enabled player spawn".into(),
            ));
        }
        out
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Acknowledgement,
}
#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub entity: Option<Uuid>,
    pub message: String,
}
impl Diagnostic {
    pub fn error(code: &str, entity: Option<Uuid>, message: String) -> Self {
        Self {
            code: code.into(),
            severity: Severity::Error,
            entity,
            message,
        }
    }
}

struct Command {
    label: String,
    before: Document,
    after: Document,
}
pub struct EditorDocument {
    document: Document,
    undo: Vec<Command>,
    redo: Vec<Command>,
    frozen: bool,
    pub revision: u64,
}
impl EditorDocument {
    pub fn new(document: Document) -> Result<Self> {
        document.validate()?;
        Ok(Self {
            document,
            undo: Vec::new(),
            redo: Vec::new(),
            frozen: false,
            revision: 0,
        })
    }
    pub fn document(&self) -> &Document {
        &self.document
    }
    pub fn freeze(&mut self, frozen: bool) {
        self.frozen = frozen;
    }
    pub fn edit(
        &mut self,
        label: impl Into<String>,
        edit: impl FnOnce(&mut Document) -> Result<()>,
    ) -> Result<()> {
        if self.frozen {
            return Err("document is frozen during Play".into());
        }
        let mut next = self.document.clone();
        edit(&mut next)?;
        next.validate()?;
        if next.bytes() != self.document.bytes() {
            self.undo.push(Command {
                label: label.into(),
                before: self.document.clone(),
                after: next.clone(),
            });
            if self.undo.len() > 128 {
                self.undo.remove(0);
            }
            self.document = next;
            self.redo.clear();
            self.revision += 1;
        }
        Ok(())
    }
    pub fn undo(&mut self) -> Result<()> {
        if self.frozen {
            return Err("document is frozen during Play".into());
        }
        if let Some(command) = self.undo.pop() {
            self.document = command.before.clone();
            self.redo.push(command);
            self.revision += 1;
        }
        Ok(())
    }
    pub fn redo(&mut self) -> Result<()> {
        if self.frozen {
            return Err("document is frozen during Play".into());
        }
        if let Some(command) = self.redo.pop() {
            self.document = command.after.clone();
            self.undo.push(command);
            self.revision += 1;
        }
        Ok(())
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|c| c.label.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn commands_are_reversible_and_play_cannot_mutate_document() {
        let mut doc = Document::default();
        let layer = doc.add_layer("Layer");
        let original = doc.bytes();
        let mut editor = EditorDocument::new(doc).unwrap();
        editor
            .edit("Create", |d| {
                d.editable_layer(layer)?
                    .entities
                    .push(Entity::new("Marker"));
                Ok(())
            })
            .unwrap();
        let created = editor.document().bytes();
        editor.undo().unwrap();
        assert_eq!(editor.document().bytes(), original);
        editor.redo().unwrap();
        assert_eq!(editor.document().bytes(), created);
        editor.freeze(true);
        assert!(editor.undo().is_err());
        assert!(editor.edit("Invalid", |_| Ok(())).is_err());
        assert_eq!(editor.document().bytes(), created);
    }
    #[test]
    fn unknown_payloads_and_large_numbers_survive() {
        let raw = r#"{ "future": 123456789012345678901234567890, "nested": [1,2] }"#;
        let opaque = Component {
            version: 99,
            data: RawValue::from_string(raw.into()).unwrap(),
            extra: Extras::new(),
        };
        let encoded = serde_json::to_string(&opaque).unwrap();
        let decoded: Component = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.data.get(), raw);
        let mut known = Component::new(json!({"position":[0,0,0],"future":{"large":123}}));
        known.set_field("position", json!([1, 2, 3])).unwrap();
        assert_eq!(known.value().unwrap()["future"]["large"], 123);
    }
    #[test]
    fn excluded_unknown_components_do_not_block_play() {
        let mut doc = Document::default();
        let id = doc.add_layer("Future");
        let mut entity = Entity::new("Unknown");
        entity
            .components
            .insert("future.traffic".into(), Component::new(json!({})));
        doc.layers.get_mut(&id).unwrap().entities.push(entity);
        assert_eq!(doc.play_diagnostics().len(), 1);
        doc.layers.get_mut(&id).unwrap().include_in_play = false;
        assert!(doc.play_diagnostics().is_empty());
    }
}
