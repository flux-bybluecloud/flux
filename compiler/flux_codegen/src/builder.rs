pub struct IrBuilder {
    pub output: String,
    next_reg: usize,
}

impl IrBuilder {
    pub fn new() -> Self {
        Self {
            output: String::new(),
            next_reg: 1,
        }
    }

    pub fn new_reg(&mut self) -> usize {
        let reg = self.next_reg;
        self.next_reg += 1;
        reg
    }

    pub fn emit(&mut self, instr: &str) {
        self.output.push_str(instr);
        self.output.push('\n');
    }

    pub fn reset_regs(&mut self) {
        self.next_reg = 1;
    }
}

impl Default for IrBuilder {
    fn default() -> Self {
        Self::new()
    }
}
