/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_453951a04967873cc563c42e0abcebaeef6d3aa8c9c651b7d7c35453c599bfbf
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00650310 at 0x650310
 * Full response: ../rea/009-codec-header-function.json
 */

bool FUN_00650310(uint *param_1)

{
  uint uVar1;
  
  uVar1 = *param_1;
  if (uVar1 < 0x57574153) {
    if (((uVar1 == 0x57574152) || (uVar1 == 0x46465548)) || (uVar1 == 0x504d4f43)) {
      return (char)param_1[1] == '\x01';
    }
  }
  else if (uVar1 == 0x5a4c444a) {
    return (char)param_1[1] == '\x02';
  }
  return false;
}

