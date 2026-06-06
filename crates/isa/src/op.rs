#[rustfmt::skip]
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]
pub enum  RiscvOp {
    #[default] Nop, 
    Add,
    Addi,
    Mul, 
    Lb,
    Sb,
    Beq,
    Jal, Jalr,
    Fld, Fsd,
    Fadd,
    Fmul,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FuKind {
    LoadStore,
    IntALU,
    IntMulDiv,
    FpAddSub,
    FpMulDiv,
    Branch,
    None,
}

pub struct ExecContext {
    pub src1: u64,
    pub src2: u64,
    pub current_pc: u64,
    pub imm: Option<u64>,
}

pub enum ExecResult {
    RegWrite { val: u64 },
    MemWrite { addr: u64, val: u64 },
    BranchTaken { target_pc: u64 },
    NoEffect,
}

pub trait Schedulable {
    fn dispatch_target(&self) -> FuKind;
}

pub trait Computable {
    fn exec(&self, ctx: &ExecContext) -> ExecResult;
}

pub trait Op: Schedulable + Computable {}
impl<T: Schedulable + Computable> Op for T {}

impl Schedulable for RiscvOp {
    fn dispatch_target(&self) -> FuKind {
        use RiscvOp::*;

        match self {
            Lb | Sb | Fld | Fsd => FuKind::LoadStore,
            Beq | Jal | Jalr => FuKind::Branch,
            Mul => FuKind::IntMulDiv,
            Fadd => FuKind::FpAddSub,
            Fmul => FuKind::FpMulDiv,
            Nop => FuKind::None,
            _ => FuKind::IntALU,
        }
    }
}

impl Computable for RiscvOp {
    fn exec(&self, ctx: &ExecContext) -> ExecResult {
        use ExecResult::*;
        use RiscvOp::*;

        match self {
            Add => RegWrite {
                val: ctx.src1.wrapping_add(ctx.src2),
            },
            Addi => RegWrite {
                val: ctx.src1.wrapping_add(
                    ctx.imm
                        .expect("ADDI evoked without an immediate in context."),
                ),
            },
            _ => NoEffect,
        }
    }
}
