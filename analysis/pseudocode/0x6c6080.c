/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_6d7a902cc7f2c49fe274ac438100940fc6c0b85295c03ffc1f7d51a08b0f51fe
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006c6080 at 0x6c6080
 * Full response: ../rea/027-effect-function.json
 */

void FUN_006c6080(void)

{
  undefined4 *puVar1;
  int *piVar2;
  int in_ECX;
  undefined1 local_4 [4];
  
  piVar2 = *(int **)(in_ECX + 0x48);
  puVar1 = (undefined4 *)(in_ECX + 0x48);
  if (piVar2 != (int *)0x0) {
    (**(code **)(*piVar2 + 0x114))(piVar2);
    (**(code **)(*(int *)*puVar1 + 8))((int *)*puVar1);
    *puVar1 = 0;
  }
  D3DXCreateEffectFromResourceA
            (DAT_00982bdc,0,(&PTR_s_IDI_WORLD_FX_008f9be8)[*(int *)(in_ECX + 4) * 0x24],0,0,0,
             DAT_00982c84,puVar1,local_4);
  FUN_006c5500();
  FUN_006c5e60();
  return;
}

