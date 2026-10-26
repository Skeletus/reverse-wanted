// Decode an ABKC x86 controller only after documenting its import-index fixups.
// @category NFSMW
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.data.*;
import ghidra.program.model.symbol.SourceType;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;

public class M5WhineTranny extends GhidraScript {
    public void run() throws Exception {
        String[] args = getScriptArgs();
        Path output = Paths.get(args[0]);
        Files.createDirectories(output);
        currentProgram.getMemory().createInitializedBlock("analyst_import_stubs", toAddr(0x40000), 0x1000, (byte)0, monitor, false);
        for (int i = 0; i < 36; i++) {
            Address entry = toAddr(0x40000 + i * 16);
            currentProgram.getMemory().setByte(entry, (byte)0xc3);
            disassemble(entry);
            Function f = createFunction(entry, "AEMS_IMPORT_"+i);
            f.setCallingConvention("__cdecl");
            f.setReturnType(DWordDataType.dataType, SourceType.USER_DEFINED);
            f.addParameter(new ParameterImpl("node", new PointerDataType(DWordDataType.dataType), currentProgram), SourceType.USER_DEFINED);
            f.setStackPurgeSize(0);
        }
        StringBuilder patch = new StringBuilder("ANALYST-ONLY import-index replacements; NOT original relative call targets.\n");
        for (String line: Files.readAllLines(Paths.get(args[1]))) {
            if (line.isBlank() || line.startsWith("#")) continue;
            String[] fields = line.split(",");
            long offset = Long.parseLong(fields[0], 16);
            int index = Integer.parseInt(fields[1]);
            Address operand = toAddr(offset+1);
            int original = currentProgram.getMemory().getInt(operand);
            if (original != index) throw new IllegalStateException("Import operand differs");
            int replacement = (int)(0x40000 + index*16 - (offset+5));
            currentProgram.getMemory().setInt(operand, replacement);
            patch.append(String.format("file%04x index%d -> analyst_stub%08x (only 1-node-pointer signature inferred from pushESI)\n", offset, index, 0x40000+index*16));
        }
        Address entry = toAddr(0xa4);
        disassemble(entry);
        Function f = createFunction(entry, "ABKC_Controller_a4");
        f.setCallingConvention("__cdecl");
        f.addParameter(new ParameterImpl("graph", new PointerDataType(DWordDataType.dataType), currentProgram), SourceType.USER_DEFINED);
        DecompInterface decompiler = new DecompInterface();
        decompiler.openProgram(currentProgram);
        try {
            DecompileResults d = decompiler.decompileFunction(f, 90, monitor);
            String text = "Source: "+currentProgram.getExecutablePath()+"\nSHA256: "+currentProgram.getExecutableSHA256()+"\n"+patch+"\n";
            text += d.decompileCompleted() ? d.getDecompiledFunction().getC() : "FAILED: "+d.getErrorMessage();
            text += "\nPATCHED-SCRATCH ASSEMBLY; raw original retained separately\n";
            InstructionIterator instructions = currentProgram.getListing().getInstructions(f.getBody(), true);
            while (instructions.hasNext()) { Instruction ins = instructions.next(); text += ins.getAddress()+" "+ins+"\n"; }
            Files.writeString(output.resolve("controller.txt"), text, StandardCharsets.UTF_8);
        } finally { decompiler.dispose(); }
    }
}
