/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_d3ed007646e20824345188769f4361517927c2c1765f90efaeecdd49da1f7a65
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006589a0 at 0x6589a0
 * Full response: ../rea/034-chunk-dispatch-function.json
 */

void FUN_006589a0(uint param_1,int param_2)

{
  uint uVar1;
  int iVar2;
  
  uVar1 = param_1 + param_2;
  for (; param_1 < uVar1; param_1 = param_1 + 8 + *(int *)(param_1 + 4)) {
    FUN_0045ce40();
    iVar2 = FUN_0064a8b0(param_1);
    if (iVar2 == 0) {
                    /* WARNING: Subroutine does not return */
      __break();
    }
  }
  if (DAT_00925874 != '\0') {
    return;
  }
  FUN_0045ce40();
  if (DAT_00915fe4 != 0) {
    FUN_00505350();
  }
  FUN_004facb0();
  return;
}

