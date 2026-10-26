// Bounded original audio-shift jump-table recovery. No full-program analysis.
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Function;

public class M5AudioShift extends M5Focused {
    protected void configureTypes() throws Exception {
        long[] targets = {0x4c4f3b,0x4c51b6,0x4c5220,0x4c5255,
            0x4c534c,0x4c542d,0x4c54cf,0x4bbafb,0x4bbb0d,
            0x4bbbb7,0x4bbbc8};
        for (long target : targets) disassemble(toAddr(target));
        // Source jump tables and bounded returns establish these extents.
        // Include original case blocks in their actual owning function.
        long[][] ranges = {{0x4c4db0,0x4c54e7},{0x4bbae0,0x4bbb40},
            {0x4bbb60,0x4bbbf8}};
        for (long[] range : ranges) {
            Function f = getFunctionAt(toAddr(range[0]));
            if (f == null) throw new IllegalStateException("Missing explicit seed");
            f.setBody(new AddressSet(toAddr(range[0]),toAddr(range[1])));
            f.setStackPurgeSize(4);
        }
    }
    protected String typeNotes() {
        return "Bounded original jump-table targets decoded; function ranges expanded to original RET; no analyst parameter type guesses";
    }
}
