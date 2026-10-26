/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_3b378f1c15f168fad39a81621df32193047da2e8de99e097acfefe1f18540607
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00737b60 at 0x737b60
 * Full response: ..\rea\053-wheelradius-get.json
 */

undefined4 FUN_00737b60(int param_1,undefined4 *param_2)

{
  undefined4 uVar1;
  int in_ECX;
  
  if (*(int *)(in_ECX + 0x318) != 0) {
    uVar1 = *(undefined4 *)
             ((param_1 + 1) * 0x10 + *(int *)(*(int *)(in_ECX + 0x318) + 0x17b4) + 0xc);
    *param_2 = uVar1;
    return CONCAT31((int3)((uint)uVar1 >> 8),1);
  }
  return 0;
}

