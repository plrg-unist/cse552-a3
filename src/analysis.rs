use std::collections::HashMap;

use rustc_middle::{
    mir::{
        BinOp, Body, Local, Location, Place, Rvalue, Statement, StatementKind, Terminator,
        TerminatorKind,
    },
    ty::TyCtxt,
};

use crate::domains::*;

/// Runs interval analysis on the MIR body of the function `f`.
pub fn analyze(tcx: TyCtxt<'_>) -> HashMap<Location, AbsState> {
    for def_id in tcx.hir_body_owners() {
        if tcx.item_name(def_id.to_def_id()).as_str() == "f" {
            let body = tcx.optimized_mir(def_id);

            use crate::rustc_middle::mir::visit::Visitor as _;
            let mut visitor = CmpVisitor::default();
            visitor.visit_body(body);

            let analysis = IntervalAnalysis {
                cmp_assigns: visitor.cmp_assigns,
            };
            let mut states = analysis.find_fixed_point(body);
            analysis.narrow_fixed_point(body, &mut states);

            return states;
        }
    }
    unreachable!()
}

/// Holds the transfer logic and fixed-point procedures for interval analysis.
struct IntervalAnalysis {
    /// Remembers each boolean comparison temporary as `(op, tested_local, constant)`
    /// so `SwitchInt` transfer can refine the corresponding branch states.
    cmp_assigns: HashMap<Local, (BinOp, Local, i32)>,
}

impl IntervalAnalysis {
    /// Computes a widening-based fixed point.
    fn find_fixed_point(&self, body: &Body<'_>) -> HashMap<Location, AbsState> {
        // number of function parameters
        let _arg_count = body.arg_count;

        todo!()
    }

    /// Refines the widened result by propagating information with narrowing.
    fn narrow_fixed_point(&self, _body: &Body<'_>, _states: &mut HashMap<Location, AbsState>) {
        todo!()
    }

    /// Applies the abstract semantics of one assignment statement.
    fn transfer_stmt(&self, stmt: &Statement<'_>, state: &AbsState) -> AbsState {
        if let StatementKind::Assign(box (_, r)) = &stmt.kind {
            match r {
                Rvalue::Use(_) => todo!(),
                Rvalue::BinaryOp(op, _) => match op {
                    BinOp::Add => todo!(),
                    BinOp::Sub => todo!(),
                    BinOp::Mul => todo!(),
                    BinOp::Div => todo!(),
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Eq | BinOp::Ne => {
                        state.clone()
                    }
                    _ => panic!("unsupported"),
                },
                _ => panic!("unsupported"),
            }
        } else {
            panic!("unsupported")
        }
    }

    /// Propagates an abstract state through one terminator to its successors.
    fn transfer_term(&self, term: &Terminator<'_>, _state: &AbsState) -> Vec<(AbsState, Location)> {
        match &term.kind {
            TerminatorKind::Goto { .. } => todo!(),
            TerminatorKind::SwitchInt { discr, targets } => {
                let discr = discr.place().unwrap().local;
                let (_binop, _l, _r) = self.cmp_assigns[&discr];
                let _true_branch = targets.target_for_value(1);
                let _false_branch = targets.otherwise();
                todo!()
            }
            TerminatorKind::Return => todo!(),
            _ => panic!("unsupported"),
        }
    }
}

impl AbsState {
    /// Joins two abstract states.
    fn join(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Widens two abstract states.
    fn widen(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Narrows two abstract states.
    fn narrow(&self, _other: &Self) -> Self {
        todo!()
    }
}

impl Interval {
    /// Returns the least upper bound of two intervals.
    fn join(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Applies interval widening to accelerate convergence.
    fn widen(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Returns the greatest lower bound of two intervals.
    fn meet(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Refines widened bounds.
    fn narrow(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer addition.
    fn add(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer subtraction.
    fn sub(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer multiplication.
    fn mul(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer division.
    fn div(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Keeps only values that are strictly smaller than `n`.
    fn filter_lt(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are smaller than or equal to `n`.
    fn filter_le(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are strictly greater than `n`.
    fn filter_gt(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are greater than or equal to `n`.
    fn filter_ge(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are equal to `n`.
    fn filter_eq(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are different from `n`.
    fn filter_ne(&self, _n: i32) -> Self {
        todo!()
    }
}

/// Records comparison assignments so branch transfer can recover the tested condition.
#[derive(Default, Debug, Clone)]
struct CmpVisitor {
    /// Maps a temporary boolean local to the comparison `(op, tested_local, constant)`.
    cmp_assigns: HashMap<Local, (BinOp, Local, i32)>,
}

impl<'tcx> rustc_middle::mir::visit::Visitor<'tcx> for CmpVisitor {
    /// Collects assignments of the form `tmp = x cop c` for later `SwitchInt` filtering.
    fn visit_assign(&mut self, place: &Place<'tcx>, rvalue: &Rvalue<'tcx>, location: Location) {
        self.super_assign(place, rvalue, location);
        if let Rvalue::BinaryOp(
            op @ (BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Eq | BinOp::Ne),
            box (l, r),
        ) = rvalue
            && let Some(l) = l.place()
            && let Some(r) = r.constant()
        {
            self.cmp_assigns.insert(
                place.local,
                (*op, l.local, r.const_.try_to_scalar_int().unwrap().to_i32()),
            );
        }
    }
}
