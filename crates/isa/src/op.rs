pub mod op {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum FuKind {
        LoadStore,
        IntALU,
        IntMulDiv,
        FpAddSub,
        FpMulDiv,
        Branch
    }
    
    pub struct ExecContext {
        pub src1: u64,
        pub src2: u64,
        pub current_pc: u64,
        pub imm: Option<u64>
    }

    pub trait Schedulable {
        fn dispatch_target(&self) -> FuKind;
    }

    pub trait Computable {
        fn exec(&self, op_1: u64, op_2: u64) -> u64;
    }

    pub trait Op: Schedulable + Computable {}
    impl<T:Schedulable + Computable> Op for T {}
}