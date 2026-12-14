//! Drag tables: the drag coefficient as a function of the Mach number (C# `Drag/DragTable.cs`,
//! `DragTableNode.cs`, `DragTableDataPoint.cs`, `DragTableId.cs`).

mod ballistic_coefficient;
mod bc_curve;
mod drg;
mod standard;

use std::fmt;
use std::str::FromStr;
use std::sync::LazyLock;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use ballistic_coefficient::{BallisticCoefficient, BallisticCoefficientValueType};
pub use bc_curve::BcAtMach;
pub use drg::DrgDragTable;

use crate::Error;

/// The identifier of a drag table (C# `DragTableId`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DragTableId {
    /// Ingalls: flat base, 2 caliber nose ogive; the most common bullet type.
    G1,
    /// Aberdeen J projectiles.
    G2,
    /// Short 7.5° boat tail, 6.19 caliber long tangent ogive.
    G5,
    /// Flat base, 6 caliber secant ogive.
    G6,
    /// Long 7.5° boat tail, 10 caliber tangent ogive; low-drag long-range bullets.
    G7,
    /// Flat base, 10 caliber secant ogive.
    G8,
    /// GI.
    GI,
    /// Sphere.
    GS,
    /// A custom table, passed directly to the calculation.
    GC,
    /// Slugs, rimfire and airgun pellets.
    RA4,
}

impl DragTableId {
    /// All identifiers, in the order of the C# enum.
    pub const ALL: [DragTableId; 10] = [
        DragTableId::G1,
        DragTableId::G2,
        DragTableId::G5,
        DragTableId::G6,
        DragTableId::G7,
        DragTableId::G8,
        DragTableId::GI,
        DragTableId::GS,
        DragTableId::GC,
        DragTableId::RA4,
    ];

    /// The name, as in C# (`"G7"`, `"RA4"`).
    pub const fn name(self) -> &'static str {
        match self {
            DragTableId::G1 => "G1",
            DragTableId::G2 => "G2",
            DragTableId::G5 => "G5",
            DragTableId::G6 => "G6",
            DragTableId::G7 => "G7",
            DragTableId::G8 => "G8",
            DragTableId::GI => "GI",
            DragTableId::GS => "GS",
            DragTableId::GC => "GC",
            DragTableId::RA4 => "RA4",
        }
    }
}

impl fmt::Display for DragTableId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for DragTableId {
    type Err = Error;

    /// The exact (case-sensitive) name.
    fn from_str(text: &str) -> Result<Self, Error> {
        DragTableId::ALL
            .into_iter()
            .find(|id| id.name() == text)
            .ok_or_else(|| Error::UnknownDragTable(text.to_owned()))
    }
}

impl Serialize for DragTableId {
    /// The name, `"G7"`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for DragTableId {
    /// The exact (case-sensitive) name.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(FromStrVisitor::<DragTableId>::new(
            "a drag table name such as \"G7\"",
        ))
    }
}

/// A serde visitor that reads a string through `FromStr` (the text forms of the drag table id
/// and the ballistic coefficient).
pub(crate) struct FromStrVisitor<T> {
    expecting: &'static str,
    marker: std::marker::PhantomData<T>,
}

impl<T> FromStrVisitor<T> {
    pub(crate) fn new(expecting: &'static str) -> Self {
        FromStrVisitor {
            expecting,
            marker: std::marker::PhantomData,
        }
    }
}

impl<T: FromStr<Err = Error>> serde::de::Visitor<'_> for FromStrVisitor<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.expecting)
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<T, E> {
        text.parse().map_err(E::custom)
    }
}

/// A source point of a drag table (C# `DragTableDataPoint`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DragTablePoint {
    /// The velocity as a Mach number.
    pub mach: f64,
    /// The drag coefficient at that velocity.
    pub drag_coefficient: f64,
}

impl DragTablePoint {
    /// Creates a point.
    pub const fn new(mach: f64, drag_coefficient: f64) -> Self {
        DragTablePoint {
            mach,
            drag_coefficient,
        }
    }
}

/// A node of a drag table: a source point and the quadratic `Cd(M) = c + M·(b + a·M)` used from
/// this node's Mach number up to the next node's (C# `DragTableNode`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragTableNode {
    mach: f64,
    drag_coefficient: f64,
    a: f64,
    b: f64,
    c: f64,
}

impl DragTableNode {
    /// The Mach number where the node's range starts.
    pub fn mach(&self) -> f64 {
        self.mach
    }

    /// The drag coefficient of the source point.
    pub fn drag_coefficient(&self) -> f64 {
        self.drag_coefficient
    }

    /// The drag coefficient at `mach` by the node's approximation (C# `CalculateDrag`).
    #[inline]
    pub fn calculate_drag(&self, mach: f64) -> f64 {
        self.c + mach * (self.b + self.a * mach)
    }
}

/// A drag table (C# `DragTable`): the nodes in ascending Mach order. The C# linked list
/// (`Previous`/`Next`) is replaced by indices into [`nodes`](Self::nodes).
#[derive(Clone, Debug, PartialEq)]
pub struct DragTable {
    id: DragTableId,
    nodes: Vec<DragTableNode>,
}

static G1: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::G1, standard::G1));
static G2: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::G2, standard::G2));
static G5: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::G5, standard::G5));
static G6: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::G6, standard::G6));
static G7: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::G7, standard::G7));
static G8: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::G8, standard::G8));
static GI: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::GI, standard::GI));
static GS: LazyLock<DragTable> = LazyLock::new(|| DragTable::build(DragTableId::GS, standard::GS));
static RA4: LazyLock<DragTable> =
    LazyLock::new(|| DragTable::build(DragTableId::RA4, standard::RA4));

impl DragTable {
    /// The standard table, built once per process and shared (C# `DragTable.Get`). `GC` has no
    /// standard table: [`Error::CustomDragTableRequired`].
    pub fn standard(id: DragTableId) -> Result<&'static DragTable, Error> {
        Ok(match id {
            DragTableId::G1 => &G1,
            DragTableId::G2 => &G2,
            DragTableId::G5 => &G5,
            DragTableId::G6 => &G6,
            DragTableId::G7 => &G7,
            DragTableId::G8 => &G8,
            DragTableId::GI => &GI,
            DragTableId::GS => &GS,
            DragTableId::RA4 => &RA4,
            DragTableId::GC => return Err(Error::CustomDragTableRequired),
        })
    }

    /// A custom (`GC`) table from measured points, e.g. radar data: at least two points in
    /// strictly ascending Mach order (the checks of the C# `DrgDragTable` constructor).
    pub fn custom(points: &[DragTablePoint]) -> Result<DragTable, Error> {
        if points.len() < 2 {
            return Err(Error::InvalidDragTable(
                "at least two drag points are required",
            ));
        }
        if points.windows(2).any(|w| w[1].mach <= w[0].mach) {
            return Err(Error::InvalidDragTable(
                "the drag points must be sorted in ascending order by the Mach number",
            ));
        }
        Ok(DragTable::build(DragTableId::GC, points))
    }

    /// C# `DragTable(DragTableDataPoint[])`: the first node is the line through the first two
    /// points, every interior node the parabola through itself and its neighbours, the last
    /// node a constant. Requires at least two points.
    fn build(id: DragTableId, points: &[DragTablePoint]) -> DragTable {
        let n = points.len();
        let mut nodes = Vec::with_capacity(n);

        let rate = (points[1].drag_coefficient - points[0].drag_coefficient)
            / (points[1].mach - points[0].mach);
        nodes.push(DragTableNode {
            mach: points[0].mach,
            drag_coefficient: points[0].drag_coefficient,
            a: 0.0,
            b: rate,
            c: points[0].drag_coefficient - points[0].mach * rate,
        });

        // the rest as 2nd degree polynomials on three adjacent points
        for i in 1..n - 1 {
            let x1 = points[i - 1].mach;
            let x2 = points[i].mach;
            let x3 = points[i + 1].mach;

            let y1 = points[i - 1].drag_coefficient;
            let y2 = points[i].drag_coefficient;
            let y3 = points[i + 1].drag_coefficient;

            let a = ((y3 - y1) * (x2 - x1) - (y2 - y1) * (x3 - x1))
                / ((x3 * x3 - x1 * x1) * (x2 - x1) - (x2 * x2 - x1 * x1) * (x3 - x1));
            let b = (y2 - y1 - a * (x2 * x2 - x1 * x1)) / (x2 - x1);
            let c = y1 - (a * x1 * x1 + b * x1);

            nodes.push(DragTableNode {
                mach: points[i].mach,
                drag_coefficient: points[i].drag_coefficient,
                a,
                b,
                c,
            });
        }

        nodes.push(DragTableNode {
            mach: points[n - 1].mach,
            drag_coefficient: points[n - 1].drag_coefficient,
            a: 0.0,
            b: 0.0,
            c: points[n - 1].drag_coefficient,
        });
        DragTable { id, nodes }
    }

    /// The identifier (`GC` for a custom table).
    pub fn id(&self) -> DragTableId {
        self.id
    }

    /// The nodes, in ascending Mach order.
    pub fn nodes(&self) -> &[DragTableNode] {
        &self.nodes
    }

    /// The number of nodes (C# `Count`).
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Always `false`: a table has at least two nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The index of the node **nearest** to `mach` (a binary search, then the closer of the two
    /// neighbours; C# `Find`).
    pub fn find(&self, mach: f64) -> usize {
        let nodes = &self.nodes;
        let mut lo = 0;
        let mut hi = nodes.len() - 1;
        while hi - lo > 1 {
            // C#: (int)Math.Floor((mhi + mlo) / 2.0), the same for non-negative indices
            let mid = (hi + lo) / 2;
            if nodes[mid].mach < mach {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if (nodes[hi].mach - mach) > (mach - nodes[lo].mach) {
            lo
        } else {
            hi
        }
    }

    /// Whether `mach` is in the range of node `index`: from its Mach number up to the next
    /// node's, the last node open-ended (C# `DragTableNode.In`).
    pub fn node_contains(&self, index: usize, mach: f64) -> bool {
        if mach < self.nodes[index].mach {
            return false;
        }
        match self.nodes.get(index + 1) {
            None => true,
            Some(next) => mach < next.mach,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C# `DragTableTest.TestTable`, for every standard table (C# checks G1, G2, G7, G8, GS).
    #[test]
    fn nodes_reproduce_their_points() {
        for id in DragTableId::ALL {
            if id == DragTableId::GC {
                continue;
            }
            let table = DragTable::standard(id).unwrap();
            let nodes = table.nodes();
            for point in nodes {
                let index = table.find(point.mach + 0.01);
                let node = &nodes[index];
                assert!(node.mach < point.mach + 0.01, "{id}");
                assert!(
                    nodes
                        .get(index + 1)
                        .is_none_or(|next| next.mach > point.mach),
                    "{id}"
                );
                let close = |a: f64, b: f64| (a - b).abs() <= 1e-7;
                assert!(
                    close(node.calculate_drag(point.mach), point.drag_coefficient),
                    "{id}"
                );
                if let Some(next) = nodes.get(index + 1) {
                    assert!(
                        close(node.calculate_drag(next.mach), next.drag_coefficient),
                        "{id}"
                    );
                }
            }
        }
    }

    #[test]
    fn standard_tables_have_the_csharp_point_counts() {
        let counts = [
            (DragTableId::G1, 79),
            (DragTableId::G2, 85),
            (DragTableId::G5, 76),
            (DragTableId::G6, 79),
            (DragTableId::G7, 84),
            (DragTableId::G8, 78),
            (DragTableId::GI, 81),
            (DragTableId::GS, 81),
            (DragTableId::RA4, 87),
        ];
        for (id, count) in counts {
            let table = DragTable::standard(id).unwrap();
            assert_eq!((table.id(), table.len()), (id, count));
            assert_eq!(table.nodes()[0].mach(), 0.0, "{id}");
        }
        assert_eq!(
            DragTable::standard(DragTableId::GC),
            Err(Error::CustomDragTableRequired)
        );
    }

    #[test]
    fn standard_tables_are_shared() {
        let a = DragTable::standard(DragTableId::G7).unwrap();
        let b = DragTable::standard(DragTableId::G7).unwrap();
        assert!(std::ptr::eq(a, b));
    }

    #[test]
    fn custom_table_points_are_checked() {
        let p = DragTablePoint::new;
        let table = DragTable::custom(&[p(0.0, 0.14), p(1.0, 0.30), p(5.0, 0.25)]).unwrap();
        assert_eq!((table.id(), table.len()), (DragTableId::GC, 3));
        assert!(matches!(
            DragTable::custom(&[p(0.0, 0.14)]),
            Err(Error::InvalidDragTable(_))
        ));
        assert!(matches!(
            DragTable::custom(&[p(1.0, 0.14), p(0.0, 0.30)]),
            Err(Error::InvalidDragTable(_))
        ));
        assert!(matches!(
            DragTable::custom(&[p(1.0, 0.14), p(1.0, 0.30)]),
            Err(Error::InvalidDragTable(_))
        ));
    }

    #[test]
    fn find_returns_the_nearest_node_and_clamps() {
        let table = DragTable::standard(DragTableId::G1).unwrap();
        assert_eq!(table.find(-1.0), 0);
        assert_eq!(table.find(100.0), table.len() - 1);
        // nodes at 0.00 and 0.05: 0.02 is nearer the first, 0.03 the second
        assert_eq!(table.find(0.02), 0);
        assert_eq!(table.find(0.03), 1);
        assert!(table.node_contains(0, 0.02));
        assert!(!table.node_contains(1, 0.02));
        assert!(table.node_contains(table.len() - 1, 100.0));
    }

    #[test]
    fn drag_table_ids_round_trip() {
        for id in DragTableId::ALL {
            assert_eq!(id.name().parse::<DragTableId>(), Ok(id));
            assert_eq!(id.to_string(), id.name());
        }
        assert_eq!(
            "g7".parse::<DragTableId>(),
            Err(Error::UnknownDragTable("g7".to_owned()))
        );
    }
}
