use oxurack_mod_turingmachine::ShiftRegister;
use std::num::NonZeroUsize;
fn main() {
    let lengths=[2,3,4,5,6,8,12,16];
    let mut dac_mismatch=[0usize;8]; let mut feedback_mismatch=0;
    let mut main_bit_mismatch=[0usize;8]; let mut shift_mismatch=0;
    for word in 0..=u16::MAX {
        let mut r=ShiftRegister::new();
        for bit in (0..16).rev() { r.clock(word & (1<<bit)!=0); }
        for (i,len) in lengths.into_iter().enumerate() {
            let n=NonZeroUsize::new(len).unwrap();
            dac_mismatch[i]+=usize::from(r.dac_byte(n)!=(word&255) as u8);
            feedback_mismatch+=usize::from(r.feedback_bit(n)!=(word&(1<<(len-1))!=0));
            main_bit_mismatch[i]+=usize::from(r.pulse_bit(n)!=(word&1!=0));
        }
        for bit in [false,true] {
            let mut shifted=r.clone(); shifted.clock(bit);
            shift_mismatch+=usize::from(shifted.bits()!=word.wrapping_mul(2)|u16::from(bit));
        }
    }
    println!("denominator=65536 register states per length; lengths={lengths:?}");
    println!("fixed_DAC_mismatches={dac_mismatch:?}");
    println!("newest_main_pulse_bit_mismatches={main_bit_mismatch:?}");
    println!("feedback_mismatches={feedback_mismatch}/524288");
    println!("shift_mismatches={shift_mismatch}/131072");
    assert_eq!(dac_mismatch,[0,0,0,0,0,0,65280,65280]);
    assert_eq!(feedback_mismatch,0); assert_eq!(shift_mismatch,0);
    assert_eq!(main_bit_mismatch,[32768;8]);
}
