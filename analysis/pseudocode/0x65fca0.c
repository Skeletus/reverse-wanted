/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_848ee4a57a268f96c15580c645fcfbb2a45c75bfe114b635861699d84d43cd73
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0065fca0 at 0x65fca0
 * Full response: ../rea/031-resource-ctor-function.json
 */

void FUN_0065fca0(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
                 undefined4 param_5)

{
  undefined4 uVar1;
  int iVar2;
  int in_ECX;
  
  *(undefined4 *)(in_ECX + 0xc) = param_2;
  *(undefined1 *)(in_ECX + 8) = 1;
  *(undefined4 *)(in_ECX + 0x10) = param_3;
  *(undefined4 *)(in_ECX + 0x14) = param_4;
  *(undefined4 *)(in_ECX + 0x18) = param_5;
  uVar1 = FUN_00461970(param_1);
  *(undefined4 *)(in_ECX + 0x1c) = uVar1;
  *(undefined4 *)(in_ECX + 0x20) = 0;
  *(undefined4 *)(in_ECX + 0x2c) = 0;
  *(undefined4 *)(in_ECX + 0x30) = 0;
  *(undefined4 *)(in_ECX + 0x4c) = 0;
  *(undefined4 *)(in_ECX + 0x44) = 0;
  *(undefined4 *)(in_ECX + 0x48) = 0;
  *(undefined4 *)(in_ECX + 0x34) = 0;
  *(undefined4 *)(in_ECX + 0x38) = 0;
  *(undefined4 *)(in_ECX + 0x28) = 0x2000;
  uVar1 = FUN_00461970(param_1);
  *(undefined4 *)(in_ECX + 0x24) = uVar1;
  *(undefined4 *)(in_ECX + 0x20) = 0;
  iVar2 = FUN_0065f740(*(undefined4 *)(in_ECX + 0x1c));
  *(int *)(in_ECX + 0x40) = iVar2;
  if (iVar2 < 0) {
    *(undefined4 *)(in_ECX + 0x40) = 0;
  }
  *(undefined4 *)(in_ECX + 0x3c) = 0;
  if ((*(int *)(in_ECX + 0x40) != 0) && (*(int *)(in_ECX + 0x18) != 0)) {
    *(int *)(in_ECX + 0x40) = *(int *)(in_ECX + 0x18);
  }
  return;
}

