/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_9a91fcd535f1f088c38caf6b44bd2e0fc901aa99ff33f405f7f0ca65d42a15a7
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00650350 at 0x650350
 * Full response: ../rea/020-codec-dispatch-function.json
 */

undefined4 FUN_00650350(uint *param_1,int param_2)

{
  uint uVar1;
  undefined4 uVar2;
  
  if ((param_1 != (uint *)0x0) && (param_2 != 0)) {
    uVar1 = *param_1;
    if (uVar1 < 0x57574153) {
      if (uVar1 == 0x57574152) {
        uVar2 = FUN_00650160();
        return uVar2;
      }
      if (uVar1 == 0x46465548) {
        uVar2 = FUN_006500f0();
        return uVar2;
      }
      if (uVar1 == 0x504d4f43) {
        uVar2 = FUN_006501f0();
        return uVar2;
      }
    }
    else if (uVar1 == 0x5a4c444a) {
      uVar2 = FUN_0064db40();
      return uVar2;
    }
  }
  return 0;
}

