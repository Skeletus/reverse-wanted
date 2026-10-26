// Focused Ghidra recovery for entry points missed by default auto-analysis.
// Invoke with -noanalysis; only explicit seeds and their disassembly are admitted.
// @category NFSMW
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;

public class M5Focused extends GhidraScript {
    protected void configureTypes() throws Exception {}
    protected String typeNotes() { return "No analyst type refinements"; }
    public void run() throws Exception {
        String[] args = getScriptArgs();
        Path output = Paths.get(args[0]);
        Files.createDirectories(output);
        // Define all supplied seeds before decompilation so direct callees have
        // decoded RET stack effects. Do not guess parameter meanings or types.
        for (int i = 1; i < args.length; i++) {
            Address entry = toAddr(args[i]);
            disassemble(entry);
            Function f = getFunctionAt(entry);
            if (f == null) f = createFunction(entry, "M5_" + args[i]);
            if (f == null) throw new IllegalStateException("Cannot create seed " + entry);
            InstructionIterator body = currentProgram.getListing().getInstructions(f.getBody(), true);
            Integer purge = null;
            boolean conflict = false;
            while (body.hasNext()) {
                Instruction ins = body.next();
                if (ins.getMnemonicString().equals("RET")) {
                    int n = ins.getNumOperands() == 0 ? 0 : (int)ins.getScalar(0).getUnsignedValue();
                    if (purge != null && purge != n) conflict = true;
                    purge = n;
                }
            }
            if (purge != null && !conflict) f.setStackPurgeSize(purge);
        }
        configureTypes();
        DecompInterface decompiler = new DecompInterface();
        decompiler.openProgram(currentProgram);
        try {
            for (int i = 1; i < args.length; i++) {
                Address entry = toAddr(args[i]);
                disassemble(entry);
                Function f = getFunctionAt(entry);
                if (f == null) f = createFunction(entry, "M5_" + args[i]);
                if (f == null) throw new IllegalStateException("Cannot create seed " + entry);
                StringBuilder result = new StringBuilder();
                result.append("Target: ").append(currentProgram.getExecutablePath()).append("\nSHA256: ")
                    .append(currentProgram.getExecutableSHA256()).append("\nEntry: ").append(entry)
                    .append("\nMethod: explicit seed disassembly; no default auto-analysis\nBody: ")
                    .append(f.getBody()).append("\nType provenance: ").append(typeNotes()).append("\n\n");
                DecompileResults d = decompiler.decompileFunction(f, 90, monitor);
                if (d.decompileCompleted()) result.append(d.getDecompiledFunction().getC());
                else result.append("Decompile failed: ").append(d.getErrorMessage());
                result.append("\nASSEMBLY AND REFERENCES\n");
                InstructionIterator instructions = currentProgram.getListing().getInstructions(f.getBody(), true);
                while (instructions.hasNext()) {
                    Instruction instruction = instructions.next();
                    result.append(instruction.getAddress()).append(" ").append(instruction).append("\n");
                    for (Reference reference : instruction.getReferencesFrom())
                        result.append("  ").append(reference.getReferenceType()).append(" -> ").append(reference.getToAddress()).append("\n");
                }
                result.append("\nENTRY XREFS (bounded to decoded seeds)\n");
                for (Reference reference : getReferencesTo(entry))
                    result.append(reference.getFromAddress()).append(" ").append(reference.getReferenceType()).append("\n");
                Files.writeString(output.resolve(args[i] + ".txt"), result.toString(), StandardCharsets.UTF_8);
                println("M5 exported " + entry);
            }
        } finally { decompiler.dispose(); }
    }
}
