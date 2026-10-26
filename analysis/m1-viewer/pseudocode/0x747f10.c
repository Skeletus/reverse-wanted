/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_b54c15c64457550977763c2b745947fd12954bfdd41124982303597457790524
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00747f10 at 0x747f10
 * Full response: ..\rea\018-wheel.json
 */

void FUN_00747f10(int param_1)

{
  uint uVar1;
  int iVar2;
  int *in_ECX;
  undefined1 local_40 [64];
  
  if ((param_1 < 1) || (4 < param_1)) {
    if ((param_1 < 5) || (0xc < param_1)) {
      *(undefined1 *)((int)in_ECX + 7) = 0;
    }
    else {
      *(undefined1 *)((int)in_ECX + 7) = 2;
    }
  }
  else {
    *(undefined1 *)((int)in_ECX + 7) = 1;
  }
  FUN_004647c0(local_40,"DUMMY_SKIN%d",param_1);
  uVar1 = FUN_00460bf0(local_40);
  in_ECX[0xf] = -(uint)(*(char *)(*in_ECX * 0xd0 + 199 + DAT_009b09d8) != '\0') & uVar1;
  FUN_004647c0(local_40,"DUMMY_WHEEL%d",param_1);
  iVar2 = FUN_00460bf0(local_40);
  in_ECX[0x10] = iVar2;
  FUN_004647c0(local_40,"DUMMY_SPINNER%d",param_1);
  iVar2 = FUN_00460bf0(local_40);
  in_ECX[0x11] = iVar2;
  return;
}

