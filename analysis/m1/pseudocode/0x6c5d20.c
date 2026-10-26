/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_2634a28d84aca446ad54b1c4bee86013bddd6da94c22ad450981ef9026da6d91
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006c5d20 at 0x6c5d20
 * Full response: ..\rea\018-format-table-function.json
 */

void FUN_006c5d20(void)

{
  undefined4 *puVar1;
  int *piVar2;
  
  piVar2 = &DAT_0093de78;
  do {
    puVar1 = (undefined4 *)*piVar2;
    if (puVar1[0x12] != 0) {
      if (puVar1 != (undefined4 *)0x0) {
        (**(code **)*puVar1)(1);
      }
      *piVar2 = 0;
    }
    piVar2 = piVar2 + 1;
  } while ((int)piVar2 < 0x93def4);
  if (DAT_00982c84 != (int *)0x0) {
    (**(code **)(*DAT_00982c84 + 8))(DAT_00982c84);
    DAT_00982c84 = (int *)0x0;
  }
  return;
}

