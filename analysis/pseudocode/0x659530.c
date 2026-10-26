/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_5b6ed8a1bd5897fa3ab4d4ac81a1c909cb734e058c3734d61024fa34e9cfcb67
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00659530 at 0x659530
 * Full response: ../rea/018-stream-function.json
 */

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_00659530(void)

{
  undefined4 uVar1;
  undefined1 local_80 [64];
  undefined1 local_40 [64];
  
  FUN_004647c0(local_80,"TRACKS\\STREAM%s.BUN",DAT_009a3a20 + 0x40);
  uVar1 = FUN_00768ca0(local_80,local_40,0x40);
  FUN_0064b3b0(uVar1);
  FUN_007224f0();
  if (((DAT_0091cf90[300] & 4U) == 0) || (*DAT_0091cf90 != '\x02')) {
    uVar1 = 0;
  }
  else {
    uVar1 = 1;
  }
  FUN_0072c070(local_40,uVar1);
  if (DAT_00925e84 != '\0') {
    DAT_00925e84 = '\0';
  }
  DAT_00925e70 = &LAB_00666fa0;
  _DAT_00925e78 = "BeginGameFlowLoadTrack";
  _DAT_00925e74 = 0;
  return;
}

