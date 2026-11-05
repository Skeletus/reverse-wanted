
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00500000 <.text+0xff000>:
  500000:	8b 01                	mov    eax,DWORD PTR [ecx]
  500002:	8b 08                	mov    ecx,DWORD PTR [eax]
  500004:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  500007:	89 0a                	mov    DWORD PTR [edx],ecx
  500009:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50000c:	c3                   	ret
  50000d:	cc                   	int3
  50000e:	cc                   	int3
  50000f:	cc                   	int3
  500010:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  500013:	85 d2                	test   edx,edx
  500015:	75 03                	jne    0x50001a
  500017:	33 c0                	xor    eax,eax
  500019:	c3                   	ret
  50001a:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  50001d:	2b c2                	sub    eax,edx
  50001f:	c1 f8 03             	sar    eax,0x3
  500022:	c3                   	ret
  500023:	cc                   	int3
  500024:	cc                   	int3
  500025:	cc                   	int3
  500026:	cc                   	int3
  500027:	cc                   	int3
  500028:	cc                   	int3
  500029:	cc                   	int3
  50002a:	cc                   	int3
  50002b:	cc                   	int3
  50002c:	cc                   	int3
  50002d:	cc                   	int3
  50002e:	cc                   	int3
  50002f:	cc                   	int3
  500030:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  500033:	85 d2                	test   edx,edx
  500035:	75 03                	jne    0x50003a
  500037:	33 c0                	xor    eax,eax
  500039:	c3                   	ret
  50003a:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  50003d:	2b c2                	sub    eax,edx
  50003f:	c1 f8 03             	sar    eax,0x3
  500042:	c3                   	ret
  500043:	cc                   	int3
  500044:	cc                   	int3
  500045:	cc                   	int3
  500046:	cc                   	int3
  500047:	cc                   	int3
  500048:	cc                   	int3
  500049:	cc                   	int3
  50004a:	cc                   	int3
  50004b:	cc                   	int3
  50004c:	cc                   	int3
  50004d:	cc                   	int3
  50004e:	cc                   	int3
  50004f:	cc                   	int3
  500050:	8b c1                	mov    eax,ecx
  500052:	c3                   	ret
  500053:	cc                   	int3
  500054:	cc                   	int3
  500055:	cc                   	int3
  500056:	cc                   	int3
  500057:	cc                   	int3
  500058:	cc                   	int3
  500059:	cc                   	int3
  50005a:	cc                   	int3
  50005b:	cc                   	int3
  50005c:	cc                   	int3
  50005d:	cc                   	int3
  50005e:	cc                   	int3
  50005f:	cc                   	int3
  500060:	c3                   	ret
  500061:	cc                   	int3
  500062:	cc                   	int3
  500063:	cc                   	int3
  500064:	cc                   	int3
  500065:	cc                   	int3
  500066:	cc                   	int3
  500067:	cc                   	int3
  500068:	cc                   	int3
  500069:	cc                   	int3
  50006a:	cc                   	int3
  50006b:	cc                   	int3
  50006c:	cc                   	int3
  50006d:	cc                   	int3
  50006e:	cc                   	int3
  50006f:	cc                   	int3
  500070:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500074:	85 c0                	test   eax,eax
  500076:	74 19                	je     0x500091
  500078:	c7 44 24 08 00 00 00 	mov    DWORD PTR [esp+0x8],0x0
  50007f:	00 
  500080:	c1 e0 03             	shl    eax,0x3
  500083:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  500087:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50008c:	e9 3f 29 0d 00       	jmp    0x5d29d0
  500091:	33 c0                	xor    eax,eax
  500093:	c2 08 00             	ret    0x8
  500096:	cc                   	int3
  500097:	cc                   	int3
  500098:	cc                   	int3
  500099:	cc                   	int3
  50009a:	cc                   	int3
  50009b:	cc                   	int3
  50009c:	cc                   	int3
  50009d:	cc                   	int3
  50009e:	cc                   	int3
  50009f:	cc                   	int3
  5000a0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5000a4:	85 c0                	test   eax,eax
  5000a6:	74 19                	je     0x5000c1
  5000a8:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5000ac:	6a 00                	push   0x0
  5000ae:	8d 14 cd 00 00 00 00 	lea    edx,[ecx*8+0x0]
  5000b5:	52                   	push   edx
  5000b6:	50                   	push   eax
  5000b7:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5000bc:	e8 af 02 0d 00       	call   0x5d0370
  5000c1:	c2 08 00             	ret    0x8
  5000c4:	cc                   	int3
  5000c5:	cc                   	int3
  5000c6:	cc                   	int3
  5000c7:	cc                   	int3
  5000c8:	cc                   	int3
  5000c9:	cc                   	int3
  5000ca:	cc                   	int3
  5000cb:	cc                   	int3
  5000cc:	cc                   	int3
  5000cd:	cc                   	int3
  5000ce:	cc                   	int3
  5000cf:	cc                   	int3
  5000d0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5000d2:	c3                   	ret
  5000d3:	cc                   	int3
  5000d4:	cc                   	int3
  5000d5:	cc                   	int3
  5000d6:	cc                   	int3
  5000d7:	cc                   	int3
  5000d8:	cc                   	int3
  5000d9:	cc                   	int3
  5000da:	cc                   	int3
  5000db:	cc                   	int3
  5000dc:	cc                   	int3
  5000dd:	cc                   	int3
  5000de:	cc                   	int3
  5000df:	cc                   	int3
  5000e0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5000e2:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5000e6:	2b 01                	sub    eax,DWORD PTR [ecx]
  5000e8:	f7 d8                	neg    eax
  5000ea:	1b c0                	sbb    eax,eax
  5000ec:	40                   	inc    eax
  5000ed:	c2 04 00             	ret    0x4
  5000f0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5000f2:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5000f6:	2b 01                	sub    eax,DWORD PTR [ecx]
  5000f8:	f7 d8                	neg    eax
  5000fa:	1b c0                	sbb    eax,eax
  5000fc:	40                   	inc    eax
  5000fd:	c2 04 00             	ret    0x4
  500100:	8b 01                	mov    eax,DWORD PTR [ecx]
  500102:	c3                   	ret
  500103:	cc                   	int3
  500104:	cc                   	int3
  500105:	cc                   	int3
  500106:	cc                   	int3
  500107:	cc                   	int3
  500108:	cc                   	int3
  500109:	cc                   	int3
  50010a:	cc                   	int3
  50010b:	cc                   	int3
  50010c:	cc                   	int3
  50010d:	cc                   	int3
  50010e:	cc                   	int3
  50010f:	cc                   	int3
  500110:	8b c1                	mov    eax,ecx
  500112:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500116:	8b 11                	mov    edx,DWORD PTR [ecx]
  500118:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  50011c:	89 10                	mov    DWORD PTR [eax],edx
  50011e:	8b 11                	mov    edx,DWORD PTR [ecx]
  500120:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  500123:	c2 08 00             	ret    0x8
  500126:	cc                   	int3
  500127:	cc                   	int3
  500128:	cc                   	int3
  500129:	cc                   	int3
  50012a:	cc                   	int3
  50012b:	cc                   	int3
  50012c:	cc                   	int3
  50012d:	cc                   	int3
  50012e:	cc                   	int3
  50012f:	cc                   	int3
  500130:	8b 01                	mov    eax,DWORD PTR [ecx]
  500132:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500136:	2b 01                	sub    eax,DWORD PTR [ecx]
  500138:	f7 d8                	neg    eax
  50013a:	1b c0                	sbb    eax,eax
  50013c:	40                   	inc    eax
  50013d:	c2 04 00             	ret    0x4
  500140:	8b 01                	mov    eax,DWORD PTR [ecx]
  500142:	c3                   	ret
  500143:	cc                   	int3
  500144:	cc                   	int3
  500145:	cc                   	int3
  500146:	cc                   	int3
  500147:	cc                   	int3
  500148:	cc                   	int3
  500149:	cc                   	int3
  50014a:	cc                   	int3
  50014b:	cc                   	int3
  50014c:	cc                   	int3
  50014d:	cc                   	int3
  50014e:	cc                   	int3
  50014f:	cc                   	int3
  500150:	8b c1                	mov    eax,ecx
  500152:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500156:	8b 11                	mov    edx,DWORD PTR [ecx]
  500158:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  50015c:	89 10                	mov    DWORD PTR [eax],edx
  50015e:	8b 11                	mov    edx,DWORD PTR [ecx]
  500160:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  500163:	c2 08 00             	ret    0x8
  500166:	cc                   	int3
  500167:	cc                   	int3
  500168:	cc                   	int3
  500169:	cc                   	int3
  50016a:	cc                   	int3
  50016b:	cc                   	int3
  50016c:	cc                   	int3
  50016d:	cc                   	int3
  50016e:	cc                   	int3
  50016f:	cc                   	int3
  500170:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500174:	83 c0 15             	add    eax,0x15
  500177:	c3                   	ret
  500178:	cc                   	int3
  500179:	cc                   	int3
  50017a:	cc                   	int3
  50017b:	cc                   	int3
  50017c:	cc                   	int3
  50017d:	cc                   	int3
  50017e:	cc                   	int3
  50017f:	cc                   	int3
  500180:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500184:	c3                   	ret
  500185:	cc                   	int3
  500186:	cc                   	int3
  500187:	cc                   	int3
  500188:	cc                   	int3
  500189:	cc                   	int3
  50018a:	cc                   	int3
  50018b:	cc                   	int3
  50018c:	cc                   	int3
  50018d:	cc                   	int3
  50018e:	cc                   	int3
  50018f:	cc                   	int3
  500190:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500194:	83 c0 04             	add    eax,0x4
  500197:	c3                   	ret
  500198:	cc                   	int3
  500199:	cc                   	int3
  50019a:	cc                   	int3
  50019b:	cc                   	int3
  50019c:	cc                   	int3
  50019d:	cc                   	int3
  50019e:	cc                   	int3
  50019f:	cc                   	int3
  5001a0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5001a4:	83 c0 08             	add    eax,0x8
  5001a7:	c3                   	ret
  5001a8:	cc                   	int3
  5001a9:	cc                   	int3
  5001aa:	cc                   	int3
  5001ab:	cc                   	int3
  5001ac:	cc                   	int3
  5001ad:	cc                   	int3
  5001ae:	cc                   	int3
  5001af:	cc                   	int3
  5001b0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5001b4:	83 c0 0c             	add    eax,0xc
  5001b7:	c3                   	ret
  5001b8:	cc                   	int3
  5001b9:	cc                   	int3
  5001ba:	cc                   	int3
  5001bb:	cc                   	int3
  5001bc:	cc                   	int3
  5001bd:	cc                   	int3
  5001be:	cc                   	int3
  5001bf:	cc                   	int3
  5001c0:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  5001c3:	c3                   	ret
  5001c4:	cc                   	int3
  5001c5:	cc                   	int3
  5001c6:	cc                   	int3
  5001c7:	cc                   	int3
  5001c8:	cc                   	int3
  5001c9:	cc                   	int3
  5001ca:	cc                   	int3
  5001cb:	cc                   	int3
  5001cc:	cc                   	int3
  5001cd:	cc                   	int3
  5001ce:	cc                   	int3
  5001cf:	cc                   	int3
  5001d0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5001d4:	c3                   	ret
  5001d5:	cc                   	int3
  5001d6:	cc                   	int3
  5001d7:	cc                   	int3
  5001d8:	cc                   	int3
  5001d9:	cc                   	int3
  5001da:	cc                   	int3
  5001db:	cc                   	int3
  5001dc:	cc                   	int3
  5001dd:	cc                   	int3
  5001de:	cc                   	int3
  5001df:	cc                   	int3
  5001e0:	8b c1                	mov    eax,ecx
  5001e2:	c2 04 00             	ret    0x4
  5001e5:	cc                   	int3
  5001e6:	cc                   	int3
  5001e7:	cc                   	int3
  5001e8:	cc                   	int3
  5001e9:	cc                   	int3
  5001ea:	cc                   	int3
  5001eb:	cc                   	int3
  5001ec:	cc                   	int3
  5001ed:	cc                   	int3
  5001ee:	cc                   	int3
  5001ef:	cc                   	int3
  5001f0:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5001f4:	85 c9                	test   ecx,ecx
  5001f6:	74 18                	je     0x500210
  5001f8:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  5001fc:	8d 04 40             	lea    eax,[eax+eax*2]
  5001ff:	6a 00                	push   0x0
  500201:	c1 e0 03             	shl    eax,0x3
  500204:	50                   	push   eax
  500205:	51                   	push   ecx
  500206:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50020b:	e8 60 01 0d 00       	call   0x5d0370
  500210:	c2 08 00             	ret    0x8
  500213:	cc                   	int3
  500214:	cc                   	int3
  500215:	cc                   	int3
  500216:	cc                   	int3
  500217:	cc                   	int3
  500218:	cc                   	int3
  500219:	cc                   	int3
  50021a:	cc                   	int3
  50021b:	cc                   	int3
  50021c:	cc                   	int3
  50021d:	cc                   	int3
  50021e:	cc                   	int3
  50021f:	cc                   	int3
  500220:	c2 04 00             	ret    0x4
  500223:	cc                   	int3
  500224:	cc                   	int3
  500225:	cc                   	int3
  500226:	cc                   	int3
  500227:	cc                   	int3
  500228:	cc                   	int3
  500229:	cc                   	int3
  50022a:	cc                   	int3
  50022b:	cc                   	int3
  50022c:	cc                   	int3
  50022d:	cc                   	int3
  50022e:	cc                   	int3
  50022f:	cc                   	int3
  500230:	c2 04 00             	ret    0x4
  500233:	cc                   	int3
  500234:	cc                   	int3
  500235:	cc                   	int3
  500236:	cc                   	int3
  500237:	cc                   	int3
  500238:	cc                   	int3
  500239:	cc                   	int3
  50023a:	cc                   	int3
  50023b:	cc                   	int3
  50023c:	cc                   	int3
  50023d:	cc                   	int3
  50023e:	cc                   	int3
  50023f:	cc                   	int3
  500240:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500244:	83 c0 15             	add    eax,0x15
  500247:	c3                   	ret
  500248:	cc                   	int3
  500249:	cc                   	int3
  50024a:	cc                   	int3
  50024b:	cc                   	int3
  50024c:	cc                   	int3
  50024d:	cc                   	int3
  50024e:	cc                   	int3
  50024f:	cc                   	int3
  500250:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500254:	c3                   	ret
  500255:	cc                   	int3
  500256:	cc                   	int3
  500257:	cc                   	int3
  500258:	cc                   	int3
  500259:	cc                   	int3
  50025a:	cc                   	int3
  50025b:	cc                   	int3
  50025c:	cc                   	int3
  50025d:	cc                   	int3
  50025e:	cc                   	int3
  50025f:	cc                   	int3
  500260:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500264:	83 c0 04             	add    eax,0x4
  500267:	c3                   	ret
  500268:	cc                   	int3
  500269:	cc                   	int3
  50026a:	cc                   	int3
  50026b:	cc                   	int3
  50026c:	cc                   	int3
  50026d:	cc                   	int3
  50026e:	cc                   	int3
  50026f:	cc                   	int3
  500270:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500274:	83 c0 08             	add    eax,0x8
  500277:	c3                   	ret
  500278:	cc                   	int3
  500279:	cc                   	int3
  50027a:	cc                   	int3
  50027b:	cc                   	int3
  50027c:	cc                   	int3
  50027d:	cc                   	int3
  50027e:	cc                   	int3
  50027f:	cc                   	int3
  500280:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500284:	83 c0 0c             	add    eax,0xc
  500287:	c3                   	ret
  500288:	cc                   	int3
  500289:	cc                   	int3
  50028a:	cc                   	int3
  50028b:	cc                   	int3
  50028c:	cc                   	int3
  50028d:	cc                   	int3
  50028e:	cc                   	int3
  50028f:	cc                   	int3
  500290:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  500293:	c3                   	ret
  500294:	cc                   	int3
  500295:	cc                   	int3
  500296:	cc                   	int3
  500297:	cc                   	int3
  500298:	cc                   	int3
  500299:	cc                   	int3
  50029a:	cc                   	int3
  50029b:	cc                   	int3
  50029c:	cc                   	int3
  50029d:	cc                   	int3
  50029e:	cc                   	int3
  50029f:	cc                   	int3
  5002a0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5002a3:	83 c0 08             	add    eax,0x8
  5002a6:	c3                   	ret
  5002a7:	cc                   	int3
  5002a8:	cc                   	int3
  5002a9:	cc                   	int3
  5002aa:	cc                   	int3
  5002ab:	cc                   	int3
  5002ac:	cc                   	int3
  5002ad:	cc                   	int3
  5002ae:	cc                   	int3
  5002af:	cc                   	int3
  5002b0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5002b4:	c3                   	ret
  5002b5:	cc                   	int3
  5002b6:	cc                   	int3
  5002b7:	cc                   	int3
  5002b8:	cc                   	int3
  5002b9:	cc                   	int3
  5002ba:	cc                   	int3
  5002bb:	cc                   	int3
  5002bc:	cc                   	int3
  5002bd:	cc                   	int3
  5002be:	cc                   	int3
  5002bf:	cc                   	int3
  5002c0:	8b c1                	mov    eax,ecx
  5002c2:	c2 04 00             	ret    0x4
  5002c5:	cc                   	int3
  5002c6:	cc                   	int3
  5002c7:	cc                   	int3
  5002c8:	cc                   	int3
  5002c9:	cc                   	int3
  5002ca:	cc                   	int3
  5002cb:	cc                   	int3
  5002cc:	cc                   	int3
  5002cd:	cc                   	int3
  5002ce:	cc                   	int3
  5002cf:	cc                   	int3
  5002d0:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5002d4:	85 c9                	test   ecx,ecx
  5002d6:	74 18                	je     0x5002f0
  5002d8:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  5002dc:	8d 04 40             	lea    eax,[eax+eax*2]
  5002df:	6a 00                	push   0x0
  5002e1:	c1 e0 03             	shl    eax,0x3
  5002e4:	50                   	push   eax
  5002e5:	51                   	push   ecx
  5002e6:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5002eb:	e8 80 00 0d 00       	call   0x5d0370
  5002f0:	c2 08 00             	ret    0x8
  5002f3:	cc                   	int3
  5002f4:	cc                   	int3
  5002f5:	cc                   	int3
  5002f6:	cc                   	int3
  5002f7:	cc                   	int3
  5002f8:	cc                   	int3
  5002f9:	cc                   	int3
  5002fa:	cc                   	int3
  5002fb:	cc                   	int3
  5002fc:	cc                   	int3
  5002fd:	cc                   	int3
  5002fe:	cc                   	int3
  5002ff:	cc                   	int3
  500300:	c2 04 00             	ret    0x4
  500303:	cc                   	int3
  500304:	cc                   	int3
  500305:	cc                   	int3
  500306:	cc                   	int3
  500307:	cc                   	int3
  500308:	cc                   	int3
  500309:	cc                   	int3
  50030a:	cc                   	int3
  50030b:	cc                   	int3
  50030c:	cc                   	int3
  50030d:	cc                   	int3
  50030e:	cc                   	int3
  50030f:	cc                   	int3
  500310:	8b c1                	mov    eax,ecx
  500312:	c2 04 00             	ret    0x4
  500315:	cc                   	int3
  500316:	cc                   	int3
  500317:	cc                   	int3
  500318:	cc                   	int3
  500319:	cc                   	int3
  50031a:	cc                   	int3
  50031b:	cc                   	int3
  50031c:	cc                   	int3
  50031d:	cc                   	int3
  50031e:	cc                   	int3
  50031f:	cc                   	int3
  500320:	b8 ff ff ff 1f       	mov    eax,0x1fffffff
  500325:	c3                   	ret
  500326:	cc                   	int3
  500327:	cc                   	int3
  500328:	cc                   	int3
  500329:	cc                   	int3
  50032a:	cc                   	int3
  50032b:	cc                   	int3
  50032c:	cc                   	int3
  50032d:	cc                   	int3
  50032e:	cc                   	int3
  50032f:	cc                   	int3
  500330:	8b c1                	mov    eax,ecx
  500332:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500336:	89 08                	mov    DWORD PTR [eax],ecx
  500338:	c2 04 00             	ret    0x4
  50033b:	cc                   	int3
  50033c:	cc                   	int3
  50033d:	cc                   	int3
  50033e:	cc                   	int3
  50033f:	cc                   	int3
  500340:	8b c1                	mov    eax,ecx
  500342:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500346:	89 08                	mov    DWORD PTR [eax],ecx
  500348:	c2 04 00             	ret    0x4
  50034b:	cc                   	int3
  50034c:	cc                   	int3
  50034d:	cc                   	int3
  50034e:	cc                   	int3
  50034f:	cc                   	int3
  500350:	8b 01                	mov    eax,DWORD PTR [ecx]
  500352:	83 c0 0c             	add    eax,0xc
  500355:	c3                   	ret
  500356:	cc                   	int3
  500357:	cc                   	int3
  500358:	cc                   	int3
  500359:	cc                   	int3
  50035a:	cc                   	int3
  50035b:	cc                   	int3
  50035c:	cc                   	int3
  50035d:	cc                   	int3
  50035e:	cc                   	int3
  50035f:	cc                   	int3
  500360:	8b c1                	mov    eax,ecx
  500362:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500366:	89 08                	mov    DWORD PTR [eax],ecx
  500368:	c2 04 00             	ret    0x4
  50036b:	cc                   	int3
  50036c:	cc                   	int3
  50036d:	cc                   	int3
  50036e:	cc                   	int3
  50036f:	cc                   	int3
  500370:	8b 01                	mov    eax,DWORD PTR [ecx]
  500372:	83 c0 0c             	add    eax,0xc
  500375:	c3                   	ret
  500376:	cc                   	int3
  500377:	cc                   	int3
  500378:	cc                   	int3
  500379:	cc                   	int3
  50037a:	cc                   	int3
  50037b:	cc                   	int3
  50037c:	cc                   	int3
  50037d:	cc                   	int3
  50037e:	cc                   	int3
  50037f:	cc                   	int3
  500380:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500384:	83 c0 14             	add    eax,0x14
  500387:	c3                   	ret
  500388:	cc                   	int3
  500389:	cc                   	int3
  50038a:	cc                   	int3
  50038b:	cc                   	int3
  50038c:	cc                   	int3
  50038d:	cc                   	int3
  50038e:	cc                   	int3
  50038f:	cc                   	int3
  500390:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  500393:	83 c0 04             	add    eax,0x4
  500396:	c3                   	ret
  500397:	cc                   	int3
  500398:	cc                   	int3
  500399:	cc                   	int3
  50039a:	cc                   	int3
  50039b:	cc                   	int3
  50039c:	cc                   	int3
  50039d:	cc                   	int3
  50039e:	cc                   	int3
  50039f:	cc                   	int3
  5003a0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5003a4:	83 c0 14             	add    eax,0x14
  5003a7:	c3                   	ret
  5003a8:	cc                   	int3
  5003a9:	cc                   	int3
  5003aa:	cc                   	int3
  5003ab:	cc                   	int3
  5003ac:	cc                   	int3
  5003ad:	cc                   	int3
  5003ae:	cc                   	int3
  5003af:	cc                   	int3
  5003b0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5003b3:	c3                   	ret
  5003b4:	cc                   	int3
  5003b5:	cc                   	int3
  5003b6:	cc                   	int3
  5003b7:	cc                   	int3
  5003b8:	cc                   	int3
  5003b9:	cc                   	int3
  5003ba:	cc                   	int3
  5003bb:	cc                   	int3
  5003bc:	cc                   	int3
  5003bd:	cc                   	int3
  5003be:	cc                   	int3
  5003bf:	cc                   	int3
  5003c0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5003c3:	83 c0 04             	add    eax,0x4
  5003c6:	c3                   	ret
  5003c7:	cc                   	int3
  5003c8:	cc                   	int3
  5003c9:	cc                   	int3
  5003ca:	cc                   	int3
  5003cb:	cc                   	int3
  5003cc:	cc                   	int3
  5003cd:	cc                   	int3
  5003ce:	cc                   	int3
  5003cf:	cc                   	int3
  5003d0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5003d3:	83 c0 04             	add    eax,0x4
  5003d6:	c3                   	ret
  5003d7:	cc                   	int3
  5003d8:	cc                   	int3
  5003d9:	cc                   	int3
  5003da:	cc                   	int3
  5003db:	cc                   	int3
  5003dc:	cc                   	int3
  5003dd:	cc                   	int3
  5003de:	cc                   	int3
  5003df:	cc                   	int3
  5003e0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  5003e4:	8b 02                	mov    eax,DWORD PTR [edx]
  5003e6:	53                   	push   ebx
  5003e7:	56                   	push   esi
  5003e8:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  5003eb:	89 32                	mov    DWORD PTR [edx],esi
  5003ed:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  5003f0:	8a 5e 15             	mov    bl,BYTE PTR [esi+0x15]
  5003f3:	84 db                	test   bl,bl
  5003f5:	75 03                	jne    0x5003fa
  5003f7:	89 56 04             	mov    DWORD PTR [esi+0x4],edx
  5003fa:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  5003fd:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  500400:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  500403:	3b 51 04             	cmp    edx,DWORD PTR [ecx+0x4]
  500406:	75 0e                	jne    0x500416
  500408:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50040b:	5e                   	pop    esi
  50040c:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  50040f:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  500412:	5b                   	pop    ebx
  500413:	c2 04 00             	ret    0x4
  500416:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  500419:	3b 51 08             	cmp    edx,DWORD PTR [ecx+0x8]
  50041c:	75 0e                	jne    0x50042c
  50041e:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  500421:	5e                   	pop    esi
  500422:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  500425:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  500428:	5b                   	pop    ebx
  500429:	c2 04 00             	ret    0x4
  50042c:	89 01                	mov    DWORD PTR [ecx],eax
  50042e:	5e                   	pop    esi
  50042f:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  500432:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  500435:	5b                   	pop    ebx
  500436:	c2 04 00             	ret    0x4
  500439:	cc                   	int3
  50043a:	cc                   	int3
  50043b:	cc                   	int3
  50043c:	cc                   	int3
  50043d:	cc                   	int3
  50043e:	cc                   	int3
  50043f:	cc                   	int3
  500440:	8b c1                	mov    eax,ecx
  500442:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500446:	8d 14 cd 00 00 00 00 	lea    edx,[ecx*8+0x0]
  50044d:	01 10                	add    DWORD PTR [eax],edx
  50044f:	c2 04 00             	ret    0x4
  500452:	cc                   	int3
  500453:	cc                   	int3
  500454:	cc                   	int3
  500455:	cc                   	int3
  500456:	cc                   	int3
  500457:	cc                   	int3
  500458:	cc                   	int3
  500459:	cc                   	int3
  50045a:	cc                   	int3
  50045b:	cc                   	int3
  50045c:	cc                   	int3
  50045d:	cc                   	int3
  50045e:	cc                   	int3
  50045f:	cc                   	int3
  500460:	8b 01                	mov    eax,DWORD PTR [ecx]
  500462:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500466:	2b 01                	sub    eax,DWORD PTR [ecx]
  500468:	c1 f8 03             	sar    eax,0x3
  50046b:	c2 04 00             	ret    0x4
  50046e:	cc                   	int3
  50046f:	cc                   	int3
  500470:	8b c1                	mov    eax,ecx
  500472:	c7 00 00 00 00 00    	mov    DWORD PTR [eax],0x0
  500478:	c3                   	ret
  500479:	cc                   	int3
  50047a:	cc                   	int3
  50047b:	cc                   	int3
  50047c:	cc                   	int3
  50047d:	cc                   	int3
  50047e:	cc                   	int3
  50047f:	cc                   	int3
  500480:	8b c1                	mov    eax,ecx
  500482:	c7 00 00 00 00 00    	mov    DWORD PTR [eax],0x0
  500488:	c3                   	ret
  500489:	cc                   	int3
  50048a:	cc                   	int3
  50048b:	cc                   	int3
  50048c:	cc                   	int3
  50048d:	cc                   	int3
  50048e:	cc                   	int3
  50048f:	cc                   	int3
  500490:	8b c1                	mov    eax,ecx
  500492:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500496:	8b 11                	mov    edx,DWORD PTR [ecx]
  500498:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  50049c:	89 10                	mov    DWORD PTR [eax],edx
  50049e:	8a 11                	mov    dl,BYTE PTR [ecx]
  5004a0:	88 50 04             	mov    BYTE PTR [eax+0x4],dl
  5004a3:	c2 08 00             	ret    0x8
  5004a6:	cc                   	int3
  5004a7:	cc                   	int3
  5004a8:	cc                   	int3
  5004a9:	cc                   	int3
  5004aa:	cc                   	int3
  5004ab:	cc                   	int3
  5004ac:	cc                   	int3
  5004ad:	cc                   	int3
  5004ae:	cc                   	int3
  5004af:	cc                   	int3
  5004b0:	8b c1                	mov    eax,ecx
  5004b2:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5004b6:	8b 11                	mov    edx,DWORD PTR [ecx]
  5004b8:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5004bc:	89 10                	mov    DWORD PTR [eax],edx
  5004be:	8a 11                	mov    dl,BYTE PTR [ecx]
  5004c0:	88 50 04             	mov    BYTE PTR [eax+0x4],dl
  5004c3:	c2 08 00             	ret    0x8
  5004c6:	cc                   	int3
  5004c7:	cc                   	int3
  5004c8:	cc                   	int3
  5004c9:	cc                   	int3
  5004ca:	cc                   	int3
  5004cb:	cc                   	int3
  5004cc:	cc                   	int3
  5004cd:	cc                   	int3
  5004ce:	cc                   	int3
  5004cf:	cc                   	int3
  5004d0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5004d4:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  5004d7:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  5004da:	84 d2                	test   dl,dl
  5004dc:	75 0e                	jne    0x5004ec
  5004de:	8b ff                	mov    edi,edi
  5004e0:	8b c1                	mov    eax,ecx
  5004e2:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  5004e5:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  5004e8:	84 d2                	test   dl,dl
  5004ea:	74 f4                	je     0x5004e0
  5004ec:	c3                   	ret
  5004ed:	cc                   	int3
  5004ee:	cc                   	int3
  5004ef:	cc                   	int3
  5004f0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5004f4:	8b 08                	mov    ecx,DWORD PTR [eax]
  5004f6:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  5004f9:	84 d2                	test   dl,dl
  5004fb:	75 0e                	jne    0x50050b
  5004fd:	8d 49 00             	lea    ecx,[ecx+0x0]
  500500:	8b c1                	mov    eax,ecx
  500502:	8b 08                	mov    ecx,DWORD PTR [eax]
  500504:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  500507:	84 d2                	test   dl,dl
  500509:	74 f5                	je     0x500500
  50050b:	c3                   	ret
  50050c:	cc                   	int3
  50050d:	cc                   	int3
  50050e:	cc                   	int3
  50050f:	cc                   	int3
  500510:	b8 ff ff ff 1f       	mov    eax,0x1fffffff
  500515:	c3                   	ret
  500516:	cc                   	int3
  500517:	cc                   	int3
  500518:	cc                   	int3
  500519:	cc                   	int3
  50051a:	cc                   	int3
  50051b:	cc                   	int3
  50051c:	cc                   	int3
  50051d:	cc                   	int3
  50051e:	cc                   	int3
  50051f:	cc                   	int3
  500520:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500524:	85 c0                	test   eax,eax
  500526:	74 1c                	je     0x500544
  500528:	c7 44 24 08 00 00 00 	mov    DWORD PTR [esp+0x8],0x0
  50052f:	00 
  500530:	8d 04 40             	lea    eax,[eax+eax*2]
  500533:	c1 e0 03             	shl    eax,0x3
  500536:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  50053a:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50053f:	e9 8c 24 0d 00       	jmp    0x5d29d0
  500544:	33 c0                	xor    eax,eax
  500546:	c2 08 00             	ret    0x8
  500549:	cc                   	int3
  50054a:	cc                   	int3
  50054b:	cc                   	int3
  50054c:	cc                   	int3
  50054d:	cc                   	int3
  50054e:	cc                   	int3
  50054f:	cc                   	int3
  500550:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500554:	85 c0                	test   eax,eax
  500556:	74 08                	je     0x500560
  500558:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  50055c:	8b 11                	mov    edx,DWORD PTR [ecx]
  50055e:	89 10                	mov    DWORD PTR [eax],edx
  500560:	c2 08 00             	ret    0x8
  500563:	cc                   	int3
  500564:	cc                   	int3
  500565:	cc                   	int3
  500566:	cc                   	int3
  500567:	cc                   	int3
  500568:	cc                   	int3
  500569:	cc                   	int3
  50056a:	cc                   	int3
  50056b:	cc                   	int3
  50056c:	cc                   	int3
  50056d:	cc                   	int3
  50056e:	cc                   	int3
  50056f:	cc                   	int3
  500570:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500574:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  500577:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  50057a:	84 d2                	test   dl,dl
  50057c:	75 0e                	jne    0x50058c
  50057e:	8b ff                	mov    edi,edi
  500580:	8b c1                	mov    eax,ecx
  500582:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  500585:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  500588:	84 d2                	test   dl,dl
  50058a:	74 f4                	je     0x500580
  50058c:	c3                   	ret
  50058d:	cc                   	int3
  50058e:	cc                   	int3
  50058f:	cc                   	int3
  500590:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500594:	8b 08                	mov    ecx,DWORD PTR [eax]
  500596:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  500599:	84 d2                	test   dl,dl
  50059b:	75 0e                	jne    0x5005ab
  50059d:	8d 49 00             	lea    ecx,[ecx+0x0]
  5005a0:	8b c1                	mov    eax,ecx
  5005a2:	8b 08                	mov    ecx,DWORD PTR [eax]
  5005a4:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  5005a7:	84 d2                	test   dl,dl
  5005a9:	74 f5                	je     0x5005a0
  5005ab:	c3                   	ret
  5005ac:	cc                   	int3
  5005ad:	cc                   	int3
  5005ae:	cc                   	int3
  5005af:	cc                   	int3
  5005b0:	b8 ff ff ff 1f       	mov    eax,0x1fffffff
  5005b5:	c3                   	ret
  5005b6:	cc                   	int3
  5005b7:	cc                   	int3
  5005b8:	cc                   	int3
  5005b9:	cc                   	int3
  5005ba:	cc                   	int3
  5005bb:	cc                   	int3
  5005bc:	cc                   	int3
  5005bd:	cc                   	int3
  5005be:	cc                   	int3
  5005bf:	cc                   	int3
  5005c0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5005c4:	85 c0                	test   eax,eax
  5005c6:	74 1c                	je     0x5005e4
  5005c8:	c7 44 24 08 00 00 00 	mov    DWORD PTR [esp+0x8],0x0
  5005cf:	00 
  5005d0:	8d 04 40             	lea    eax,[eax+eax*2]
  5005d3:	c1 e0 03             	shl    eax,0x3
  5005d6:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  5005da:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5005df:	e9 ec 23 0d 00       	jmp    0x5d29d0
  5005e4:	33 c0                	xor    eax,eax
  5005e6:	c2 08 00             	ret    0x8
  5005e9:	cc                   	int3
  5005ea:	cc                   	int3
  5005eb:	cc                   	int3
  5005ec:	cc                   	int3
  5005ed:	cc                   	int3
  5005ee:	cc                   	int3
  5005ef:	cc                   	int3
  5005f0:	c2 04 00             	ret    0x4
  5005f3:	cc                   	int3
  5005f4:	cc                   	int3
  5005f5:	cc                   	int3
  5005f6:	cc                   	int3
  5005f7:	cc                   	int3
  5005f8:	cc                   	int3
  5005f9:	cc                   	int3
  5005fa:	cc                   	int3
  5005fb:	cc                   	int3
  5005fc:	cc                   	int3
  5005fd:	cc                   	int3
  5005fe:	cc                   	int3
  5005ff:	cc                   	int3
  500600:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500604:	85 c0                	test   eax,eax
  500606:	74 08                	je     0x500610
  500608:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  50060c:	8b 11                	mov    edx,DWORD PTR [ecx]
  50060e:	89 10                	mov    DWORD PTR [eax],edx
  500610:	c2 08 00             	ret    0x8
  500613:	cc                   	int3
  500614:	cc                   	int3
  500615:	cc                   	int3
  500616:	cc                   	int3
  500617:	cc                   	int3
  500618:	cc                   	int3
  500619:	cc                   	int3
  50061a:	cc                   	int3
  50061b:	cc                   	int3
  50061c:	cc                   	int3
  50061d:	cc                   	int3
  50061e:	cc                   	int3
  50061f:	cc                   	int3
  500620:	8b 01                	mov    eax,DWORD PTR [ecx]
  500622:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  500625:	84 d2                	test   dl,dl
  500627:	74 06                	je     0x50062f
  500629:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50062c:	89 01                	mov    DWORD PTR [ecx],eax
  50062e:	c3                   	ret
  50062f:	8b 10                	mov    edx,DWORD PTR [eax]
  500631:	53                   	push   ebx
  500632:	8a 5a 15             	mov    bl,BYTE PTR [edx+0x15]
  500635:	84 db                	test   bl,bl
  500637:	75 1a                	jne    0x500653
  500639:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  50063c:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50063f:	84 db                	test   bl,bl
  500641:	75 0c                	jne    0x50064f
  500643:	8b d0                	mov    edx,eax
  500645:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  500648:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50064b:	84 db                	test   bl,bl
  50064d:	74 f4                	je     0x500643
  50064f:	89 11                	mov    DWORD PTR [ecx],edx
  500651:	5b                   	pop    ebx
  500652:	c3                   	ret
  500653:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  500656:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  500659:	84 d2                	test   dl,dl
  50065b:	75 1e                	jne    0x50067b
  50065d:	8d 49 00             	lea    ecx,[ecx+0x0]
  500660:	8b 11                	mov    edx,DWORD PTR [ecx]
  500662:	3b 10                	cmp    edx,DWORD PTR [eax]
  500664:	75 0c                	jne    0x500672
  500666:	89 01                	mov    DWORD PTR [ecx],eax
  500668:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50066b:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50066e:	84 d2                	test   dl,dl
  500670:	74 ee                	je     0x500660
  500672:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  500675:	84 d2                	test   dl,dl
  500677:	75 02                	jne    0x50067b
  500679:	89 01                	mov    DWORD PTR [ecx],eax
  50067b:	5b                   	pop    ebx
  50067c:	c3                   	ret
  50067d:	cc                   	int3
  50067e:	cc                   	int3
  50067f:	cc                   	int3
  500680:	8b 01                	mov    eax,DWORD PTR [ecx]
  500682:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  500685:	84 d2                	test   dl,dl
  500687:	74 06                	je     0x50068f
  500689:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50068c:	89 01                	mov    DWORD PTR [ecx],eax
  50068e:	c3                   	ret
  50068f:	8b 10                	mov    edx,DWORD PTR [eax]
  500691:	53                   	push   ebx
  500692:	8a 5a 15             	mov    bl,BYTE PTR [edx+0x15]
  500695:	84 db                	test   bl,bl
  500697:	75 1a                	jne    0x5006b3
  500699:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  50069c:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50069f:	84 db                	test   bl,bl
  5006a1:	75 0c                	jne    0x5006af
  5006a3:	8b d0                	mov    edx,eax
  5006a5:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  5006a8:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5006ab:	84 db                	test   bl,bl
  5006ad:	74 f4                	je     0x5006a3
  5006af:	89 11                	mov    DWORD PTR [ecx],edx
  5006b1:	5b                   	pop    ebx
  5006b2:	c3                   	ret
  5006b3:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5006b6:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5006b9:	84 d2                	test   dl,dl
  5006bb:	75 1e                	jne    0x5006db
  5006bd:	8d 49 00             	lea    ecx,[ecx+0x0]
  5006c0:	8b 11                	mov    edx,DWORD PTR [ecx]
  5006c2:	3b 10                	cmp    edx,DWORD PTR [eax]
  5006c4:	75 0c                	jne    0x5006d2
  5006c6:	89 01                	mov    DWORD PTR [ecx],eax
  5006c8:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5006cb:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5006ce:	84 d2                	test   dl,dl
  5006d0:	74 ee                	je     0x5006c0
  5006d2:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5006d5:	84 d2                	test   dl,dl
  5006d7:	75 02                	jne    0x5006db
  5006d9:	89 01                	mov    DWORD PTR [ecx],eax
  5006db:	5b                   	pop    ebx
  5006dc:	c3                   	ret
  5006dd:	cc                   	int3
  5006de:	cc                   	int3
  5006df:	cc                   	int3
  5006e0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5006e2:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5006e5:	84 d2                	test   dl,dl
  5006e7:	75 4d                	jne    0x500736
  5006e9:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  5006ec:	53                   	push   ebx
  5006ed:	8a 5a 15             	mov    bl,BYTE PTR [edx+0x15]
  5006f0:	84 db                	test   bl,bl
  5006f2:	75 1b                	jne    0x50070f
  5006f4:	8b 02                	mov    eax,DWORD PTR [edx]
  5006f6:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5006f9:	84 db                	test   bl,bl
  5006fb:	75 0e                	jne    0x50070b
  5006fd:	8d 49 00             	lea    ecx,[ecx+0x0]
  500700:	8b d0                	mov    edx,eax
  500702:	8b 02                	mov    eax,DWORD PTR [edx]
  500704:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  500707:	84 db                	test   bl,bl
  500709:	74 f5                	je     0x500700
  50070b:	89 11                	mov    DWORD PTR [ecx],edx
  50070d:	5b                   	pop    ebx
  50070e:	c3                   	ret
  50070f:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  500712:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  500715:	84 d2                	test   dl,dl
  500717:	75 1a                	jne    0x500733
  500719:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  500720:	8b 11                	mov    edx,DWORD PTR [ecx]
  500722:	3b 50 08             	cmp    edx,DWORD PTR [eax+0x8]
  500725:	75 0c                	jne    0x500733
  500727:	89 01                	mov    DWORD PTR [ecx],eax
  500729:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50072c:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50072f:	84 d2                	test   dl,dl
  500731:	74 ed                	je     0x500720
  500733:	89 01                	mov    DWORD PTR [ecx],eax
  500735:	5b                   	pop    ebx
  500736:	c3                   	ret
  500737:	cc                   	int3
  500738:	cc                   	int3
  500739:	cc                   	int3
  50073a:	cc                   	int3
  50073b:	cc                   	int3
  50073c:	cc                   	int3
  50073d:	cc                   	int3
  50073e:	cc                   	int3
  50073f:	cc                   	int3
  500740:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  500744:	8b c1                	mov    eax,ecx
  500746:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  50074a:	89 08                	mov    DWORD PTR [eax],ecx
  50074c:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  500750:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  500753:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  500757:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  50075a:	8b 11                	mov    edx,DWORD PTR [ecx]
  50075c:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  50075f:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  500762:	8a 54 24 14          	mov    dl,BYTE PTR [esp+0x14]
  500766:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  500769:	88 50 14             	mov    BYTE PTR [eax+0x14],dl
  50076c:	c6 40 15 00          	mov    BYTE PTR [eax+0x15],0x0
  500770:	c2 14 00             	ret    0x14
  500773:	cc                   	int3
  500774:	cc                   	int3
  500775:	cc                   	int3
  500776:	cc                   	int3
  500777:	cc                   	int3
  500778:	cc                   	int3
  500779:	cc                   	int3
  50077a:	cc                   	int3
  50077b:	cc                   	int3
  50077c:	cc                   	int3
  50077d:	cc                   	int3
  50077e:	cc                   	int3
  50077f:	cc                   	int3
  500780:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  500784:	8b c1                	mov    eax,ecx
  500786:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  50078a:	89 08                	mov    DWORD PTR [eax],ecx
  50078c:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  500790:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  500793:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  500797:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  50079a:	8b 11                	mov    edx,DWORD PTR [ecx]
  50079c:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  50079f:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  5007a2:	8a 54 24 14          	mov    dl,BYTE PTR [esp+0x14]
  5007a6:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  5007a9:	88 50 14             	mov    BYTE PTR [eax+0x14],dl
  5007ac:	c6 40 15 00          	mov    BYTE PTR [eax+0x15],0x0
  5007b0:	c2 14 00             	ret    0x14
  5007b3:	cc                   	int3
  5007b4:	cc                   	int3
  5007b5:	cc                   	int3
  5007b6:	cc                   	int3
  5007b7:	cc                   	int3
  5007b8:	cc                   	int3
  5007b9:	cc                   	int3
  5007ba:	cc                   	int3
  5007bb:	cc                   	int3
  5007bc:	cc                   	int3
  5007bd:	cc                   	int3
  5007be:	cc                   	int3
  5007bf:	cc                   	int3
  5007c0:	8b c1                	mov    eax,ecx
  5007c2:	c2 04 00             	ret    0x4
  5007c5:	cc                   	int3
  5007c6:	cc                   	int3
  5007c7:	cc                   	int3
  5007c8:	cc                   	int3
  5007c9:	cc                   	int3
  5007ca:	cc                   	int3
  5007cb:	cc                   	int3
  5007cc:	cc                   	int3
  5007cd:	cc                   	int3
  5007ce:	cc                   	int3
  5007cf:	cc                   	int3
  5007d0:	8b c1                	mov    eax,ecx
  5007d2:	c2 04 00             	ret    0x4
  5007d5:	cc                   	int3
  5007d6:	cc                   	int3
  5007d7:	cc                   	int3
  5007d8:	cc                   	int3
  5007d9:	cc                   	int3
  5007da:	cc                   	int3
  5007db:	cc                   	int3
  5007dc:	cc                   	int3
  5007dd:	cc                   	int3
  5007de:	cc                   	int3
  5007df:	cc                   	int3
  5007e0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5007e4:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5007e8:	3b c2                	cmp    eax,edx
  5007ea:	74 17                	je     0x500803
  5007ec:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  5007f0:	56                   	push   esi
  5007f1:	8b 31                	mov    esi,DWORD PTR [ecx]
  5007f3:	89 30                	mov    DWORD PTR [eax],esi
  5007f5:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  5007f8:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5007fb:	83 c0 08             	add    eax,0x8
  5007fe:	3b c2                	cmp    eax,edx
  500800:	75 ef                	jne    0x5007f1
  500802:	5e                   	pop    esi
  500803:	c3                   	ret
  500804:	cc                   	int3
  500805:	cc                   	int3
  500806:	cc                   	int3
  500807:	cc                   	int3
  500808:	cc                   	int3
  500809:	cc                   	int3
  50080a:	cc                   	int3
  50080b:	cc                   	int3
  50080c:	cc                   	int3
  50080d:	cc                   	int3
  50080e:	cc                   	int3
  50080f:	cc                   	int3
  500810:	8b c1                	mov    eax,ecx
  500812:	c2 04 00             	ret    0x4
  500815:	cc                   	int3
  500816:	cc                   	int3
  500817:	cc                   	int3
  500818:	cc                   	int3
  500819:	cc                   	int3
  50081a:	cc                   	int3
  50081b:	cc                   	int3
  50081c:	cc                   	int3
  50081d:	cc                   	int3
  50081e:	cc                   	int3
  50081f:	cc                   	int3
  500820:	8b c1                	mov    eax,ecx
  500822:	c2 04 00             	ret    0x4
  500825:	cc                   	int3
  500826:	cc                   	int3
  500827:	cc                   	int3
  500828:	cc                   	int3
  500829:	cc                   	int3
  50082a:	cc                   	int3
  50082b:	cc                   	int3
  50082c:	cc                   	int3
  50082d:	cc                   	int3
  50082e:	cc                   	int3
  50082f:	cc                   	int3
  500830:	8b c1                	mov    eax,ecx
  500832:	c2 04 00             	ret    0x4
  500835:	cc                   	int3
  500836:	cc                   	int3
  500837:	cc                   	int3
  500838:	cc                   	int3
  500839:	cc                   	int3
  50083a:	cc                   	int3
  50083b:	cc                   	int3
  50083c:	cc                   	int3
  50083d:	cc                   	int3
  50083e:	cc                   	int3
  50083f:	cc                   	int3
  500840:	8b c1                	mov    eax,ecx
  500842:	c2 04 00             	ret    0x4
  500845:	cc                   	int3
  500846:	cc                   	int3
  500847:	cc                   	int3
  500848:	cc                   	int3
  500849:	cc                   	int3
  50084a:	cc                   	int3
  50084b:	cc                   	int3
  50084c:	cc                   	int3
  50084d:	cc                   	int3
  50084e:	cc                   	int3
  50084f:	cc                   	int3
  500850:	33 c0                	xor    eax,eax
  500852:	c3                   	ret
  500853:	cc                   	int3
  500854:	cc                   	int3
  500855:	cc                   	int3
  500856:	cc                   	int3
  500857:	cc                   	int3
  500858:	cc                   	int3
  500859:	cc                   	int3
  50085a:	cc                   	int3
  50085b:	cc                   	int3
  50085c:	cc                   	int3
  50085d:	cc                   	int3
  50085e:	cc                   	int3
  50085f:	cc                   	int3
  500860:	51                   	push   ecx
  500861:	8a 44 24 03          	mov    al,BYTE PTR [esp+0x3]
  500865:	59                   	pop    ecx
  500866:	c3                   	ret
  500867:	cc                   	int3
  500868:	cc                   	int3
  500869:	cc                   	int3
  50086a:	cc                   	int3
  50086b:	cc                   	int3
  50086c:	cc                   	int3
  50086d:	cc                   	int3
  50086e:	cc                   	int3
  50086f:	cc                   	int3
  500870:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500874:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  500878:	3b ca                	cmp    ecx,edx
  50087a:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50087e:	74 16                	je     0x500896
  500880:	56                   	push   esi
  500881:	8b 31                	mov    esi,DWORD PTR [ecx]
  500883:	89 30                	mov    DWORD PTR [eax],esi
  500885:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  500888:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50088b:	83 c1 08             	add    ecx,0x8
  50088e:	83 c0 08             	add    eax,0x8
  500891:	3b ca                	cmp    ecx,edx
  500893:	75 ec                	jne    0x500881
  500895:	5e                   	pop    esi
  500896:	c3                   	ret
  500897:	cc                   	int3
  500898:	cc                   	int3
  500899:	cc                   	int3
  50089a:	cc                   	int3
  50089b:	cc                   	int3
  50089c:	cc                   	int3
  50089d:	cc                   	int3
  50089e:	cc                   	int3
  50089f:	cc                   	int3
  5008a0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  5008a4:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5008a8:	3b d1                	cmp    edx,ecx
  5008aa:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  5008ae:	74 17                	je     0x5008c7
  5008b0:	56                   	push   esi
  5008b1:	8b 71 f8             	mov    esi,DWORD PTR [ecx-0x8]
  5008b4:	83 e9 08             	sub    ecx,0x8
  5008b7:	83 e8 08             	sub    eax,0x8
  5008ba:	3b ca                	cmp    ecx,edx
  5008bc:	89 30                	mov    DWORD PTR [eax],esi
  5008be:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  5008c1:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5008c4:	75 eb                	jne    0x5008b1
  5008c6:	5e                   	pop    esi
  5008c7:	c3                   	ret
  5008c8:	cc                   	int3
  5008c9:	cc                   	int3
  5008ca:	cc                   	int3
  5008cb:	cc                   	int3
  5008cc:	cc                   	int3
  5008cd:	cc                   	int3
  5008ce:	cc                   	int3
  5008cf:	cc                   	int3
  5008d0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5008d4:	85 c0                	test   eax,eax
  5008d6:	74 0e                	je     0x5008e6
  5008d8:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5008dc:	8b 11                	mov    edx,DWORD PTR [ecx]
  5008de:	89 10                	mov    DWORD PTR [eax],edx
  5008e0:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  5008e3:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5008e6:	c2 08 00             	ret    0x8
  5008e9:	cc                   	int3
  5008ea:	cc                   	int3
  5008eb:	cc                   	int3
  5008ec:	cc                   	int3
  5008ed:	cc                   	int3
  5008ee:	cc                   	int3
  5008ef:	cc                   	int3
  5008f0:	c2 04 00             	ret    0x4
  5008f3:	cc                   	int3
  5008f4:	cc                   	int3
  5008f5:	cc                   	int3
  5008f6:	cc                   	int3
  5008f7:	cc                   	int3
  5008f8:	cc                   	int3
  5008f9:	cc                   	int3
  5008fa:	cc                   	int3
  5008fb:	cc                   	int3
  5008fc:	cc                   	int3
  5008fd:	cc                   	int3
  5008fe:	cc                   	int3
  5008ff:	cc                   	int3
  500900:	51                   	push   ecx
  500901:	8a 44 24 03          	mov    al,BYTE PTR [esp+0x3]
  500905:	59                   	pop    ecx
  500906:	c3                   	ret
  500907:	cc                   	int3
  500908:	cc                   	int3
  500909:	cc                   	int3
  50090a:	cc                   	int3
  50090b:	cc                   	int3
  50090c:	cc                   	int3
  50090d:	cc                   	int3
  50090e:	cc                   	int3
  50090f:	cc                   	int3
  500910:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  500914:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  500918:	3b ca                	cmp    ecx,edx
  50091a:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50091e:	74 1a                	je     0x50093a
  500920:	56                   	push   esi
  500921:	85 c0                	test   eax,eax
  500923:	74 0a                	je     0x50092f
  500925:	8b 31                	mov    esi,DWORD PTR [ecx]
  500927:	89 30                	mov    DWORD PTR [eax],esi
  500929:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  50092c:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50092f:	83 c1 08             	add    ecx,0x8
  500932:	83 c0 08             	add    eax,0x8
  500935:	3b ca                	cmp    ecx,edx
  500937:	75 e8                	jne    0x500921
  500939:	5e                   	pop    esi
  50093a:	c3                   	ret
  50093b:	cc                   	int3
  50093c:	cc                   	int3
  50093d:	cc                   	int3
  50093e:	cc                   	int3
  50093f:	cc                   	int3
  500940:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500944:	c3                   	ret
  500945:	cc                   	int3
  500946:	cc                   	int3
  500947:	cc                   	int3
  500948:	cc                   	int3
  500949:	cc                   	int3
  50094a:	cc                   	int3
  50094b:	cc                   	int3
  50094c:	cc                   	int3
  50094d:	cc                   	int3
  50094e:	cc                   	int3
  50094f:	cc                   	int3
  500950:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  500954:	8d 0c c5 00 00 00 00 	lea    ecx,[eax*8+0x0]
  50095b:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  50095f:	01 08                	add    DWORD PTR [eax],ecx
  500961:	c3                   	ret
  500962:	cc                   	int3
  500963:	cc                   	int3
  500964:	cc                   	int3
  500965:	cc                   	int3
  500966:	cc                   	int3
  500967:	cc                   	int3
  500968:	cc                   	int3
  500969:	cc                   	int3
  50096a:	cc                   	int3
  50096b:	cc                   	int3
  50096c:	cc                   	int3
  50096d:	cc                   	int3
  50096e:	cc                   	int3
  50096f:	cc                   	int3
  500970:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500974:	25 ff 1f 00 00       	and    eax,0x1fff
  500979:	0f b6 44 08 04       	movzx  eax,BYTE PTR [eax+ecx*1+0x4]
  50097e:	c2 04 00             	ret    0x4
  500981:	cc                   	int3
  500982:	cc                   	int3
  500983:	cc                   	int3
  500984:	cc                   	int3
  500985:	cc                   	int3
  500986:	cc                   	int3
  500987:	cc                   	int3
  500988:	cc                   	int3
  500989:	cc                   	int3
  50098a:	cc                   	int3
  50098b:	cc                   	int3
  50098c:	cc                   	int3
  50098d:	cc                   	int3
  50098e:	cc                   	int3
  50098f:	cc                   	int3
  500990:	ff 01                	inc    DWORD PTR [ecx]
  500992:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  500996:	25 ff 1f 00 00       	and    eax,0x1fff
  50099b:	8d 44 08 04          	lea    eax,[eax+ecx*1+0x4]
  50099f:	fe 00                	inc    BYTE PTR [eax]
  5009a1:	c2 04 00             	ret    0x4
  5009a4:	cc                   	int3
  5009a5:	cc                   	int3
  5009a6:	cc                   	int3
  5009a7:	cc                   	int3
  5009a8:	cc                   	int3
  5009a9:	cc                   	int3
  5009aa:	cc                   	int3
  5009ab:	cc                   	int3
  5009ac:	cc                   	int3
  5009ad:	cc                   	int3
  5009ae:	cc                   	int3
  5009af:	cc                   	int3
  5009b0:	ff 09                	dec    DWORD PTR [ecx]
  5009b2:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5009b6:	25 ff 1f 00 00       	and    eax,0x1fff
  5009bb:	8d 44 08 04          	lea    eax,[eax+ecx*1+0x4]
  5009bf:	fe 08                	dec    BYTE PTR [eax]
  5009c1:	c2 04 00             	ret    0x4
  5009c4:	cc                   	int3
  5009c5:	cc                   	int3
  5009c6:	cc                   	int3
  5009c7:	cc                   	int3
  5009c8:	cc                   	int3
  5009c9:	cc                   	int3
  5009ca:	cc                   	int3
  5009cb:	cc                   	int3
  5009cc:	cc                   	int3
  5009cd:	cc                   	int3
  5009ce:	cc                   	int3
  5009cf:	cc                   	int3
  5009d0:	57                   	push   edi
  5009d1:	68 00 40 06 00       	push   0x64000
  5009d6:	e8 f5 20 15 00       	call   0x652ad0
  5009db:	68 00 40 06 00       	push   0x64000
  5009e0:	a3 28 51 91 00       	mov    ds:0x915128,eax
  5009e5:	e8 e6 20 15 00       	call   0x652ad0
  5009ea:	6a 00                	push   0x0
  5009ec:	a3 2c 51 91 00       	mov    ds:0x91512c,eax
  5009f1:	a1 28 51 91 00       	mov    eax,ds:0x915128
  5009f6:	68 e0 9d 89 00       	push   0x899de0
  5009fb:	a3 84 5f 91 00       	mov    ds:0x915f84,eax
  500a00:	05 00 40 06 00       	add    eax,0x64000
  500a05:	6a 20                	push   0x20
  500a07:	68 a0 00 00 00       	push   0xa0
  500a0c:	c7 05 7c 5f 91 00 00 	mov    DWORD PTR ds:0x915f7c,0x64000
  500a13:	40 06 00 
  500a16:	a3 88 5f 91 00       	mov    ds:0x915f88,eax
  500a1b:	c7 05 90 5f 91 00 00 	mov    DWORD PTR ds:0x915f90,0x0
  500a22:	00 00 00 
  500a25:	e8 b6 58 f6 ff       	call   0x4662e0
  500a2a:	a3 74 5f 91 00       	mov    ds:0x915f74,eax
  500a2f:	8b 48 14             	mov    ecx,DWORD PTR [eax+0x14]
  500a32:	83 e1 fd             	and    ecx,0xfffffffd
  500a35:	83 c4 18             	add    esp,0x18
  500a38:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  500a3b:	e8 d0 ad ff ff       	call   0x4fb810
  500a40:	e8 bb c2 ff ff       	call   0x4fcd00
  500a45:	e8 96 b4 ff ff       	call   0x4fbee0
  500a4a:	e8 51 fc 1b 00       	call   0x6c06a0
  500a4f:	8b 3d e8 23 8f 00    	mov    edi,DWORD PTR ds:0x8f23e8
  500a55:	33 c0                	xor    eax,eax
  500a57:	b9 2a 00 00 00       	mov    ecx,0x2a
  500a5c:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  500a5e:	e8 9d d8 1b 00       	call   0x6be300
  500a63:	e8 48 bd ff ff       	call   0x4fc7b0
  500a68:	e8 33 e5 1c 00       	call   0x6cefa0
  500a6d:	e8 fe 8d f4 ff       	call   0x449870
  500a72:	e8 49 c8 23 00       	call   0x73d2c0
  500a77:	5f                   	pop    edi
  500a78:	e9 73 5f 1e 00       	jmp    0x6e69f0
  500a7d:	cc                   	int3
  500a7e:	cc                   	int3
  500a7f:	cc                   	int3
  500a80:	e8 9b ab 1c 00       	call   0x6cb620
  500a85:	85 c0                	test   eax,eax
  500a87:	75 01                	jne    0x500a8a
  500a89:	c3                   	ret
  500a8a:	e8 11 8e f4 ff       	call   0x4498a0
  500a8f:	e8 6c ab 1c 00       	call   0x6cb600
  500a94:	e8 57 ab 1c 00       	call   0x6cb5f0
  500a99:	e8 82 d8 1b 00       	call   0x6be320
  500a9e:	e8 8d b4 ff ff       	call   0x4fbf30
  500aa3:	e8 78 c2 ff ff       	call   0x4fcd20
  500aa8:	e8 83 ad ff ff       	call   0x4fb830
  500aad:	a1 74 5f 91 00       	mov    eax,ds:0x915f74
  500ab2:	50                   	push   eax
  500ab3:	e8 78 58 f6 ff       	call   0x466330
  500ab8:	8b 0d 28 51 91 00    	mov    ecx,DWORD PTR ds:0x915128
  500abe:	51                   	push   ecx
  500abf:	e8 3c 20 15 00       	call   0x652b00
  500ac4:	8b 15 2c 51 91 00    	mov    edx,DWORD PTR ds:0x91512c
  500aca:	52                   	push   edx
  500acb:	e8 30 20 15 00       	call   0x652b00
  500ad0:	33 c0                	xor    eax,eax
  500ad2:	a3 28 51 91 00       	mov    ds:0x915128,eax
  500ad7:	a3 2c 51 91 00       	mov    ds:0x91512c,eax
  500adc:	a3 7c 5f 91 00       	mov    ds:0x915f7c,eax
  500ae1:	a3 84 5f 91 00       	mov    ds:0x915f84,eax
  500ae6:	a3 88 5f 91 00       	mov    ds:0x915f88,eax
  500aeb:	a3 90 5f 91 00       	mov    ds:0x915f90,eax
  500af0:	83 c4 0c             	add    esp,0xc
  500af3:	b8 01 00 00 00       	mov    eax,0x1
  500af8:	c3                   	ret
  500af9:	cc                   	int3
  500afa:	cc                   	int3
  500afb:	cc                   	int3
  500afc:	cc                   	int3
  500afd:	cc                   	int3
  500afe:	cc                   	int3
  500aff:	cc                   	int3
  500b00:	53                   	push   ebx
  500b01:	56                   	push   esi
  500b02:	8b 71 18             	mov    esi,DWORD PTR [ecx+0x18]
  500b05:	57                   	push   edi
  500b06:	8d 79 18             	lea    edi,[ecx+0x18]
  500b09:	3b f7                	cmp    esi,edi
  500b0b:	74 1b                	je     0x500b28
  500b0d:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  500b11:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  500b14:	50                   	push   eax
  500b15:	53                   	push   ebx
  500b16:	e8 05 02 f6 ff       	call   0x460d20
  500b1b:	83 c4 08             	add    esp,0x8
  500b1e:	85 c0                	test   eax,eax
  500b20:	74 0e                	je     0x500b30
  500b22:	8b 36                	mov    esi,DWORD PTR [esi]
  500b24:	3b f7                	cmp    esi,edi
  500b26:	75 e9                	jne    0x500b11
  500b28:	5f                   	pop    edi
  500b29:	5e                   	pop    esi
  500b2a:	33 c0                	xor    eax,eax
  500b2c:	5b                   	pop    ebx
  500b2d:	c2 04 00             	ret    0x4
  500b30:	8b 06                	mov    eax,DWORD PTR [esi]
  500b32:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  500b35:	89 01                	mov    DWORD PTR [ecx],eax
  500b37:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  500b3a:	8b 07                	mov    eax,DWORD PTR [edi]
  500b3c:	89 37                	mov    DWORD PTR [edi],esi
  500b3e:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  500b41:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  500b44:	89 06                	mov    DWORD PTR [esi],eax
  500b46:	5f                   	pop    edi
  500b47:	8b c6                	mov    eax,esi
  500b49:	5e                   	pop    esi
  500b4a:	5b                   	pop    ebx
  500b4b:	c2 04 00             	ret    0x4
  500b4e:	cc                   	int3
  500b4f:	cc                   	int3
  500b50:	53                   	push   ebx
  500b51:	56                   	push   esi
  500b52:	8b 71 18             	mov    esi,DWORD PTR [ecx+0x18]
  500b55:	57                   	push   edi
  500b56:	8d 79 18             	lea    edi,[ecx+0x18]
  500b59:	3b f7                	cmp    esi,edi
  500b5b:	74 2e                	je     0x500b8b
  500b5d:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  500b61:	8a 46 0e             	mov    al,BYTE PTR [esi+0xe]
  500b64:	84 c0                	test   al,al
  500b66:	75 1d                	jne    0x500b85
  500b68:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  500b6b:	85 c0                	test   eax,eax
  500b6d:	74 16                	je     0x500b85
  500b6f:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  500b72:	6a 18                	push   0x18
  500b74:	6a 00                	push   0x0
  500b76:	51                   	push   ecx
  500b77:	50                   	push   eax
  500b78:	53                   	push   ebx
  500b79:	e8 92 a6 ff ff       	call   0x4fb210
  500b7e:	83 c4 14             	add    esp,0x14
  500b81:	85 c0                	test   eax,eax
  500b83:	75 0e                	jne    0x500b93
  500b85:	8b 36                	mov    esi,DWORD PTR [esi]
  500b87:	3b f7                	cmp    esi,edi
  500b89:	75 d6                	jne    0x500b61
  500b8b:	5f                   	pop    edi
  500b8c:	5e                   	pop    esi
  500b8d:	33 c0                	xor    eax,eax
  500b8f:	5b                   	pop    ebx
  500b90:	c2 04 00             	ret    0x4
  500b93:	8b 06                	mov    eax,DWORD PTR [esi]
  500b95:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  500b98:	89 01                	mov    DWORD PTR [ecx],eax
  500b9a:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  500b9d:	8b 07                	mov    eax,DWORD PTR [edi]
  500b9f:	89 37                	mov    DWORD PTR [edi],esi
  500ba1:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  500ba4:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  500ba7:	89 06                	mov    DWORD PTR [esi],eax
  500ba9:	5f                   	pop    edi
  500baa:	8b c6                	mov    eax,esi
  500bac:	5e                   	pop    esi
  500bad:	5b                   	pop    ebx
  500bae:	c2 04 00             	ret    0x4
  500bb1:	cc                   	int3
  500bb2:	cc                   	int3
  500bb3:	cc                   	int3
  500bb4:	cc                   	int3
  500bb5:	cc                   	int3
  500bb6:	cc                   	int3
  500bb7:	cc                   	int3
  500bb8:	cc                   	int3
  500bb9:	cc                   	int3
  500bba:	cc                   	int3
  500bbb:	cc                   	int3
  500bbc:	cc                   	int3
  500bbd:	cc                   	int3
  500bbe:	cc                   	int3
  500bbf:	cc                   	int3
  500bc0:	53                   	push   ebx
  500bc1:	8d 59 18             	lea    ebx,[ecx+0x18]
  500bc4:	56                   	push   esi
  500bc5:	8b 33                	mov    esi,DWORD PTR [ebx]
  500bc7:	3b f3                	cmp    esi,ebx
  500bc9:	57                   	push   edi
  500bca:	74 2e                	je     0x500bfa
  500bcc:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  500bd0:	8a 46 0e             	mov    al,BYTE PTR [esi+0xe]
  500bd3:	84 c0                	test   al,al
  500bd5:	75 1d                	jne    0x500bf4
  500bd7:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  500bda:	85 c0                	test   eax,eax
  500bdc:	74 16                	je     0x500bf4
  500bde:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  500be1:	6a 18                	push   0x18
  500be3:	6a 00                	push   0x0
  500be5:	51                   	push   ecx
  500be6:	50                   	push   eax
  500be7:	57                   	push   edi
  500be8:	e8 23 a6 ff ff       	call   0x4fb210
  500bed:	83 c4 14             	add    esp,0x14
  500bf0:	85 c0                	test   eax,eax
  500bf2:	75 08                	jne    0x500bfc
  500bf4:	8b 36                	mov    esi,DWORD PTR [esi]
  500bf6:	3b f3                	cmp    esi,ebx
  500bf8:	75 d6                	jne    0x500bd0
  500bfa:	33 c0                	xor    eax,eax
  500bfc:	5f                   	pop    edi
  500bfd:	5e                   	pop    esi
  500bfe:	5b                   	pop    ebx
  500bff:	c2 04 00             	ret    0x4
  500c02:	cc                   	int3
  500c03:	cc                   	int3
  500c04:	cc                   	int3
  500c05:	cc                   	int3
  500c06:	cc                   	int3
  500c07:	cc                   	int3
  500c08:	cc                   	int3
  500c09:	cc                   	int3
  500c0a:	cc                   	int3
  500c0b:	cc                   	int3
  500c0c:	cc                   	int3
  500c0d:	cc                   	int3
  500c0e:	cc                   	int3
  500c0f:	cc                   	int3
  500c10:	81 ec 8c 00 00 00    	sub    esp,0x8c
  500c16:	53                   	push   ebx
  500c17:	55                   	push   ebp
  500c18:	8b ac 24 a0 00 00 00 	mov    ebp,DWORD PTR [esp+0xa0]
  500c1f:	56                   	push   esi
  500c20:	8b b4 24 9c 00 00 00 	mov    esi,DWORD PTR [esp+0x9c]
  500c27:	8b 06                	mov    eax,DWORD PTR [esi]
  500c29:	57                   	push   edi
  500c2a:	8b 7d 0c             	mov    edi,DWORD PTR [ebp+0xc]
  500c2d:	50                   	push   eax
  500c2e:	8b cf                	mov    ecx,edi
  500c30:	e8 1b ff ff ff       	call   0x500b50
  500c35:	8a 4e 11             	mov    cl,BYTE PTR [esi+0x11]
  500c38:	8b d8                	mov    ebx,eax
  500c3a:	8b 84 24 a4 00 00 00 	mov    eax,DWORD PTR [esp+0xa4]
  500c41:	80 e1 ef             	and    cl,0xef
  500c44:	85 c0                	test   eax,eax
  500c46:	89 5c 24 18          	mov    DWORD PTR [esp+0x18],ebx
  500c4a:	88 4e 11             	mov    BYTE PTR [esi+0x11],cl
  500c4d:	0f 85 e5 00 00 00    	jne    0x500d38
  500c53:	8b 57 30             	mov    edx,DWORD PTR [edi+0x30]
  500c56:	8b 4f 34             	mov    ecx,DWORD PTR [edi+0x34]
  500c59:	42                   	inc    edx
  500c5a:	89 57 30             	mov    DWORD PTR [edi+0x30],edx
  500c5d:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  500c60:	03 c8                	add    ecx,eax
  500c62:	89 4f 34             	mov    DWORD PTR [edi+0x34],ecx
  500c65:	8a 4e 11             	mov    cl,BYTE PTR [esi+0x11]
  500c68:	f6 c1 20             	test   cl,0x20
  500c6b:	74 12                	je     0x500c7f
  500c6d:	56                   	push   esi
  500c6e:	53                   	push   ebx
  500c6f:	8b cf                	mov    ecx,edi
  500c71:	e8 ba a8 ff ff       	call   0x4fb530
  500c76:	80 66 11 df          	and    BYTE PTR [esi+0x11],0xdf
  500c7a:	e9 b9 00 00 00       	jmp    0x500d38
  500c7f:	8b 07                	mov    eax,DWORD PTR [edi]
  500c81:	8b 6e 14             	mov    ebp,DWORD PTR [esi+0x14]
  500c84:	48                   	dec    eax
  500c85:	03 e8                	add    ebp,eax
  500c87:	f7 d0                	not    eax
  500c89:	23 e8                	and    ebp,eax
  500c8b:	f6 c1 01             	test   cl,0x1
  500c8e:	0f 84 94 00 00 00    	je     0x500d28
  500c94:	8b 4b 08             	mov    ecx,DWORD PTR [ebx+0x8]
  500c97:	51                   	push   ecx
  500c98:	8d 54 24 20          	lea    edx,[esp+0x20]
  500c9c:	68 f8 41 89 00       	push   0x8941f8
  500ca1:	52                   	push   edx
  500ca2:	e8 19 3b f6 ff       	call   0x4647c0
  500ca7:	8b 84 24 b4 00 00 00 	mov    eax,DWORD PTR [esp+0xb4]
  500cae:	0f be 00             	movsx  eax,BYTE PTR [eax]
  500cb1:	8b 5e 0c             	mov    ebx,DWORD PTR [esi+0xc]
  500cb4:	8b 17                	mov    edx,DWORD PTR [edi]
  500cb6:	83 c4 0c             	add    esp,0xc
  500cb9:	03 da                	add    ebx,edx
  500cbb:	85 c0                	test   eax,eax
  500cbd:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  500cc1:	c7 44 24 10 00 20 00 	mov    DWORD PTR [esp+0x10],0x2000
  500cc8:	00 
  500cc9:	74 2c                	je     0x500cf7
  500ccb:	50                   	push   eax
  500ccc:	e8 af 33 f6 ff       	call   0x464080
  500cd1:	83 c4 04             	add    esp,0x4
  500cd4:	3b c3                	cmp    eax,ebx
  500cd6:	7e 12                	jle    0x500cea
  500cd8:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  500cdc:	83 e0 0f             	and    eax,0xf
  500cdf:	0d 00 20 00 00       	or     eax,0x2000
  500ce4:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  500ce8:	eb 0d                	jmp    0x500cf7
  500cea:	68 40 9d 89 00       	push   0x899d40
  500cef:	e8 fc 33 f6 ff       	call   0x4640f0
  500cf4:	83 c4 04             	add    esp,0x4
  500cf7:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  500cfb:	51                   	push   ecx
  500cfc:	53                   	push   ebx
  500cfd:	e8 6e 4d f6 ff       	call   0x465a70
  500d02:	8b 5e 14             	mov    ebx,DWORD PTR [esi+0x14]
  500d05:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  500d08:	8b 0f                	mov    ecx,DWORD PTR [edi]
  500d0a:	8b d5                	mov    edx,ebp
  500d0c:	49                   	dec    ecx
  500d0d:	8d 2c 01             	lea    ebp,[ecx+eax*1]
  500d10:	f7 d1                	not    ecx
  500d12:	23 e9                	and    ebp,ecx
  500d14:	55                   	push   ebp
  500d15:	52                   	push   edx
  500d16:	e8 35 f6 14 00       	call   0x650350
  500d1b:	53                   	push   ebx
  500d1c:	e8 cf 48 f6 ff       	call   0x4655f0
  500d21:	8b 5c 24 2c          	mov    ebx,DWORD PTR [esp+0x2c]
  500d25:	83 c4 14             	add    esp,0x14
  500d28:	53                   	push   ebx
  500d29:	56                   	push   esi
  500d2a:	55                   	push   ebp
  500d2b:	ff 57 04             	call   DWORD PTR [edi+0x4]
  500d2e:	8b ac 24 b4 00 00 00 	mov    ebp,DWORD PTR [esp+0xb4]
  500d35:	83 c4 0c             	add    esp,0xc
  500d38:	85 db                	test   ebx,ebx
  500d3a:	74 03                	je     0x500d3f
  500d3c:	ff 4b 2c             	dec    DWORD PTR [ebx+0x2c]
  500d3f:	66 ff 4d 02          	dec    WORD PTR [ebp+0x2]
  500d43:	66 83 7d 02 00       	cmp    WORD PTR [ebp+0x2],0x0
  500d48:	75 22                	jne    0x500d6c
  500d4a:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  500d4d:	85 c0                	test   eax,eax
  500d4f:	74 09                	je     0x500d5a
  500d51:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  500d54:	52                   	push   edx
  500d55:	ff d0                	call   eax
  500d57:	83 c4 04             	add    esp,0x4
  500d5a:	33 c0                	xor    eax,eax
  500d5c:	89 45 0c             	mov    DWORD PTR [ebp+0xc],eax
  500d5f:	88 45 01             	mov    BYTE PTR [ebp+0x1],al
  500d62:	66 89 45 02          	mov    WORD PTR [ebp+0x2],ax
  500d66:	89 45 04             	mov    DWORD PTR [ebp+0x4],eax
  500d69:	89 45 08             	mov    DWORD PTR [ebp+0x8],eax
  500d6c:	5f                   	pop    edi
  500d6d:	5e                   	pop    esi
  500d6e:	5d                   	pop    ebp
  500d6f:	5b                   	pop    ebx
  500d70:	81 c4 8c 00 00 00    	add    esp,0x8c
  500d76:	c3                   	ret
  500d77:	cc                   	int3
  500d78:	cc                   	int3
  500d79:	cc                   	int3
  500d7a:	cc                   	int3
  500d7b:	cc                   	int3
  500d7c:	cc                   	int3
  500d7d:	cc                   	int3
  500d7e:	cc                   	int3
  500d7f:	cc                   	int3
  500d80:	81 ec 8c 00 00 00    	sub    esp,0x8c
  500d86:	55                   	push   ebp
  500d87:	8b ac 24 94 00 00 00 	mov    ebp,DWORD PTR [esp+0x94]
  500d8e:	85 ed                	test   ebp,ebp
  500d90:	89 4c 24 08          	mov    DWORD PTR [esp+0x8],ecx
  500d94:	0f 84 42 01 00 00    	je     0x500edc
  500d9a:	57                   	push   edi
  500d9b:	8b bc 24 9c 00 00 00 	mov    edi,DWORD PTR [esp+0x9c]
  500da2:	85 ff                	test   edi,edi
  500da4:	0f 84 31 01 00 00    	je     0x500edb
  500daa:	56                   	push   esi
  500dab:	8b b4 24 a4 00 00 00 	mov    esi,DWORD PTR [esp+0xa4]
  500db2:	85 f6                	test   esi,esi
  500db4:	0f 84 20 01 00 00    	je     0x500eda
  500dba:	33 c0                	xor    eax,eax
  500dbc:	66 8b 46 12          	mov    ax,WORD PTR [esi+0x12]
  500dc0:	66 85 c0             	test   ax,ax
  500dc3:	74 11                	je     0x500dd6
  500dc5:	40                   	inc    eax
  500dc6:	66 89 46 12          	mov    WORD PTR [esi+0x12],ax
  500dca:	5e                   	pop    esi
  500dcb:	5f                   	pop    edi
  500dcc:	5d                   	pop    ebp
  500dcd:	81 c4 8c 00 00 00    	add    esp,0x8c
  500dd3:	c2 0c 00             	ret    0xc
  500dd6:	8a 46 11             	mov    al,BYTE PTR [esi+0x11]
  500dd9:	a8 10                	test   al,0x10
  500ddb:	74 10                	je     0x500ded
  500ddd:	24 df                	and    al,0xdf
  500ddf:	88 46 11             	mov    BYTE PTR [esi+0x11],al
  500de2:	66 c7 46 12 01 00    	mov    WORD PTR [esi+0x12],0x1
  500de8:	e9 db 00 00 00       	jmp    0x500ec8
  500ded:	a8 01                	test   al,0x1
  500def:	b8 f0 9d 89 00       	mov    eax,0x899df0
  500df4:	75 05                	jne    0x500dfb
  500df6:	b8 78 09 89 00       	mov    eax,0x890978
  500dfb:	8b 4f 08             	mov    ecx,DWORD PTR [edi+0x8]
  500dfe:	53                   	push   ebx
  500dff:	50                   	push   eax
  500e00:	51                   	push   ecx
  500e01:	8d 54 24 24          	lea    edx,[esp+0x24]
  500e05:	68 40 3b 89 00       	push   0x893b40
  500e0a:	52                   	push   edx
  500e0b:	e8 b0 39 f6 ff       	call   0x4647c0
  500e10:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  500e14:	8b 10                	mov    edx,DWORD PTR [eax]
  500e16:	8b 5e 08             	mov    ebx,DWORD PTR [esi+0x8]
  500e19:	0f be 45 00          	movsx  eax,BYTE PTR [ebp+0x0]
  500e1d:	8a 4e 11             	mov    cl,BYTE PTR [esi+0x11]
  500e20:	83 c4 10             	add    esp,0x10
  500e23:	03 da                	add    ebx,edx
  500e25:	f6 c1 01             	test   cl,0x1
  500e28:	c7 44 24 10 00 20 00 	mov    DWORD PTR [esp+0x10],0x2000
  500e2f:	00 
  500e30:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  500e34:	74 10                	je     0x500e46
  500e36:	3b 05 ac 5f 91 00    	cmp    eax,DWORD PTR ds:0x915fac
  500e3c:	c7 44 24 10 40 20 00 	mov    DWORD PTR [esp+0x10],0x2040
  500e43:	00 
  500e44:	75 31                	jne    0x500e77
  500e46:	85 c0                	test   eax,eax
  500e48:	74 2d                	je     0x500e77
  500e4a:	50                   	push   eax
  500e4b:	e8 30 32 f6 ff       	call   0x464080
  500e50:	83 c4 04             	add    esp,0x4
  500e53:	3b c3                	cmp    eax,ebx
  500e55:	7e 13                	jle    0x500e6a
  500e57:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  500e5b:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  500e5f:	83 e0 0f             	and    eax,0xf
  500e62:	0b c8                	or     ecx,eax
  500e64:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  500e68:	eb 0d                	jmp    0x500e77
  500e6a:	68 40 9d 89 00       	push   0x899d40
  500e6f:	e8 7c 32 f6 ff       	call   0x4640f0
  500e74:	83 c4 04             	add    esp,0x4
  500e77:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  500e7b:	51                   	push   ecx
  500e7c:	53                   	push   ebx
  500e7d:	e8 ee 4b f6 ff       	call   0x465a70
  500e82:	66 ff 46 12          	inc    WORD PTR [esi+0x12]
  500e86:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  500e8a:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  500e8d:	ff 47 2c             	inc    DWORD PTR [edi+0x2c]
  500e90:	66 ff 45 02          	inc    WORD PTR [ebp+0x2]
  500e94:	8a 5e 11             	mov    bl,BYTE PTR [esi+0x11]
  500e97:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  500e9a:	6a 00                	push   0x0
  500e9c:	55                   	push   ebp
  500e9d:	56                   	push   esi
  500e9e:	80 cb 10             	or     bl,0x10
  500ea1:	68 10 0c 50 00       	push   0x500c10
  500ea6:	88 5e 11             	mov    BYTE PTR [esi+0x11],bl
  500ea9:	8b 02                	mov    eax,DWORD PTR [edx]
  500eab:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  500eae:	51                   	push   ecx
  500eaf:	8b 4f 08             	mov    ecx,DWORD PTR [edi+0x8]
  500eb2:	52                   	push   edx
  500eb3:	8b 56 14             	mov    edx,DWORD PTR [esi+0x14]
  500eb6:	48                   	dec    eax
  500eb7:	03 d0                	add    edx,eax
  500eb9:	f7 d0                	not    eax
  500ebb:	51                   	push   ecx
  500ebc:	23 d0                	and    edx,eax
  500ebe:	52                   	push   edx
  500ebf:	e8 4c 01 16 00       	call   0x661010
  500ec4:	83 c4 28             	add    esp,0x28
  500ec7:	5b                   	pop    ebx
  500ec8:	8b 57 30             	mov    edx,DWORD PTR [edi+0x30]
  500ecb:	8b 4f 34             	mov    ecx,DWORD PTR [edi+0x34]
  500ece:	42                   	inc    edx
  500ecf:	89 57 30             	mov    DWORD PTR [edi+0x30],edx
  500ed2:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  500ed5:	03 c8                	add    ecx,eax
  500ed7:	89 4f 34             	mov    DWORD PTR [edi+0x34],ecx
  500eda:	5e                   	pop    esi
  500edb:	5f                   	pop    edi
  500edc:	5d                   	pop    ebp
  500edd:	81 c4 8c 00 00 00    	add    esp,0x8c
  500ee3:	c2 0c 00             	ret    0xc
  500ee6:	cc                   	int3
  500ee7:	cc                   	int3
  500ee8:	cc                   	int3
  500ee9:	cc                   	int3
  500eea:	cc                   	int3
  500eeb:	cc                   	int3
  500eec:	cc                   	int3
  500eed:	cc                   	int3
  500eee:	cc                   	int3
  500eef:	cc                   	int3
  500ef0:	56                   	push   esi
  500ef1:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  500ef5:	56                   	push   esi
  500ef6:	e8 55 fc ff ff       	call   0x500b50
  500efb:	85 c0                	test   eax,eax
  500efd:	74 34                	je     0x500f33
  500eff:	8a 48 0e             	mov    cl,BYTE PTR [eax+0xe]
  500f02:	84 c9                	test   cl,cl
  500f04:	75 2d                	jne    0x500f33
  500f06:	8b 48 24             	mov    ecx,DWORD PTR [eax+0x24]
  500f09:	85 c9                	test   ecx,ecx
  500f0b:	74 26                	je     0x500f33
  500f0d:	8b 40 28             	mov    eax,DWORD PTR [eax+0x28]
  500f10:	6a 18                	push   0x18
  500f12:	6a 00                	push   0x0
  500f14:	50                   	push   eax
  500f15:	51                   	push   ecx
  500f16:	56                   	push   esi
  500f17:	e8 f4 a2 ff ff       	call   0x4fb210
  500f1c:	83 c4 14             	add    esp,0x14
  500f1f:	85 c0                	test   eax,eax
  500f21:	74 10                	je     0x500f33
  500f23:	8b 48 14             	mov    ecx,DWORD PTR [eax+0x14]
  500f26:	85 c9                	test   ecx,ecx
  500f28:	74 09                	je     0x500f33
  500f2a:	b8 01 00 00 00       	mov    eax,0x1
  500f2f:	5e                   	pop    esi
  500f30:	c2 04 00             	ret    0x4
  500f33:	33 c0                	xor    eax,eax
  500f35:	5e                   	pop    esi
  500f36:	c2 04 00             	ret    0x4
  500f39:	cc                   	int3
  500f3a:	cc                   	int3
  500f3b:	cc                   	int3
  500f3c:	cc                   	int3
  500f3d:	cc                   	int3
  500f3e:	cc                   	int3
  500f3f:	cc                   	int3
  500f40:	53                   	push   ebx
  500f41:	56                   	push   esi
  500f42:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  500f46:	85 f6                	test   esi,esi
  500f48:	8b d9                	mov    ebx,ecx
  500f4a:	74 67                	je     0x500fb3
  500f4c:	57                   	push   edi
  500f4d:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  500f51:	85 ff                	test   edi,edi
  500f53:	75 0c                	jne    0x500f61
  500f55:	56                   	push   esi
  500f56:	e8 f5 fb ff ff       	call   0x500b50
  500f5b:	8b f8                	mov    edi,eax
  500f5d:	85 ff                	test   edi,edi
  500f5f:	74 51                	je     0x500fb2
  500f61:	8a 47 0e             	mov    al,BYTE PTR [edi+0xe]
  500f64:	84 c0                	test   al,al
  500f66:	75 4a                	jne    0x500fb2
  500f68:	8b 47 24             	mov    eax,DWORD PTR [edi+0x24]
  500f6b:	85 c0                	test   eax,eax
  500f6d:	74 43                	je     0x500fb2
  500f6f:	8b 4f 28             	mov    ecx,DWORD PTR [edi+0x28]
  500f72:	6a 18                	push   0x18
  500f74:	6a 00                	push   0x0
  500f76:	51                   	push   ecx
  500f77:	50                   	push   eax
  500f78:	56                   	push   esi
  500f79:	e8 92 a2 ff ff       	call   0x4fb210
  500f7e:	8b f0                	mov    esi,eax
  500f80:	83 c4 14             	add    esp,0x14
  500f83:	85 f6                	test   esi,esi
  500f85:	74 2b                	je     0x500fb2
  500f87:	66 ff 4e 12          	dec    WORD PTR [esi+0x12]
  500f8b:	66 83 7e 12 00       	cmp    WORD PTR [esi+0x12],0x0
  500f90:	75 20                	jne    0x500fb2
  500f92:	e8 09 a3 1c 00       	call   0x6cb2a0
  500f97:	8a 46 11             	mov    al,BYTE PTR [esi+0x11]
  500f9a:	a8 10                	test   al,0x10
  500f9c:	74 0b                	je     0x500fa9
  500f9e:	0c 20                	or     al,0x20
  500fa0:	5f                   	pop    edi
  500fa1:	88 46 11             	mov    BYTE PTR [esi+0x11],al
  500fa4:	5e                   	pop    esi
  500fa5:	5b                   	pop    ebx
  500fa6:	c2 08 00             	ret    0x8
  500fa9:	56                   	push   esi
  500faa:	57                   	push   edi
  500fab:	8b cb                	mov    ecx,ebx
  500fad:	e8 7e a5 ff ff       	call   0x4fb530
  500fb2:	5f                   	pop    edi
  500fb3:	5e                   	pop    esi
  500fb4:	5b                   	pop    ebx
  500fb5:	c2 08 00             	ret    0x8
  500fb8:	cc                   	int3
  500fb9:	cc                   	int3
  500fba:	cc                   	int3
  500fbb:	cc                   	int3
  500fbc:	cc                   	int3
  500fbd:	cc                   	int3
  500fbe:	cc                   	int3
  500fbf:	cc                   	int3
  500fc0:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  500fc4:	53                   	push   ebx
  500fc5:	33 db                	xor    ebx,ebx
  500fc7:	85 c0                	test   eax,eax
  500fc9:	55                   	push   ebp
  500fca:	8b e9                	mov    ebp,ecx
  500fcc:	7e 73                	jle    0x501041
  500fce:	56                   	push   esi
  500fcf:	57                   	push   edi
  500fd0:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  500fd4:	8b 34 98             	mov    esi,DWORD PTR [eax+ebx*4]
  500fd7:	85 f6                	test   esi,esi
  500fd9:	74 5b                	je     0x501036
  500fdb:	56                   	push   esi
  500fdc:	8b cd                	mov    ecx,ebp
  500fde:	e8 6d fb ff ff       	call   0x500b50
  500fe3:	8b f8                	mov    edi,eax
  500fe5:	85 ff                	test   edi,edi
  500fe7:	74 4d                	je     0x501036
  500fe9:	8a 47 0e             	mov    al,BYTE PTR [edi+0xe]
  500fec:	84 c0                	test   al,al
  500fee:	75 46                	jne    0x501036
  500ff0:	8b 47 24             	mov    eax,DWORD PTR [edi+0x24]
  500ff3:	85 c0                	test   eax,eax
  500ff5:	74 3f                	je     0x501036
  500ff7:	8b 4f 28             	mov    ecx,DWORD PTR [edi+0x28]
  500ffa:	6a 18                	push   0x18
  500ffc:	6a 00                	push   0x0
  500ffe:	51                   	push   ecx
  500fff:	50                   	push   eax
  501000:	56                   	push   esi
  501001:	e8 0a a2 ff ff       	call   0x4fb210
  501006:	8b f0                	mov    esi,eax
  501008:	83 c4 14             	add    esp,0x14
  50100b:	85 f6                	test   esi,esi
  50100d:	74 27                	je     0x501036
  50100f:	66 ff 4e 12          	dec    WORD PTR [esi+0x12]
  501013:	66 83 7e 12 00       	cmp    WORD PTR [esi+0x12],0x0
  501018:	75 1c                	jne    0x501036
  50101a:	e8 81 a2 1c 00       	call   0x6cb2a0
  50101f:	8a 46 11             	mov    al,BYTE PTR [esi+0x11]
  501022:	a8 10                	test   al,0x10
  501024:	74 07                	je     0x50102d
  501026:	0c 20                	or     al,0x20
  501028:	88 46 11             	mov    BYTE PTR [esi+0x11],al
  50102b:	eb 09                	jmp    0x501036
  50102d:	56                   	push   esi
  50102e:	57                   	push   edi
  50102f:	8b cd                	mov    ecx,ebp
  501031:	e8 fa a4 ff ff       	call   0x4fb530
  501036:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  50103a:	43                   	inc    ebx
  50103b:	3b d8                	cmp    ebx,eax
  50103d:	7c 91                	jl     0x500fd0
  50103f:	5f                   	pop    edi
  501040:	5e                   	pop    esi
  501041:	5d                   	pop    ebp
  501042:	5b                   	pop    ebx
  501043:	c2 08 00             	ret    0x8
  501046:	cc                   	int3
  501047:	cc                   	int3
  501048:	cc                   	int3
  501049:	cc                   	int3
  50104a:	cc                   	int3
  50104b:	cc                   	int3
  50104c:	cc                   	int3
  50104d:	cc                   	int3
  50104e:	cc                   	int3
  50104f:	cc                   	int3
  501050:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501054:	53                   	push   ebx
  501055:	57                   	push   edi
  501056:	50                   	push   eax
  501057:	8b d9                	mov    ebx,ecx
  501059:	e8 a2 fa ff ff       	call   0x500b00
  50105e:	8b f8                	mov    edi,eax
  501060:	85 ff                	test   edi,edi
  501062:	74 2e                	je     0x501092
  501064:	8b 47 28             	mov    eax,DWORD PTR [edi+0x28]
  501067:	85 c0                	test   eax,eax
  501069:	56                   	push   esi
  50106a:	8b 77 24             	mov    esi,DWORD PTR [edi+0x24]
  50106d:	7e 22                	jle    0x501091
  50106f:	55                   	push   ebp
  501070:	8b e8                	mov    ebp,eax
  501072:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  501075:	85 c0                	test   eax,eax
  501077:	74 11                	je     0x50108a
  501079:	8b 0e                	mov    ecx,DWORD PTR [esi]
  50107b:	57                   	push   edi
  50107c:	51                   	push   ecx
  50107d:	8b cb                	mov    ecx,ebx
  50107f:	66 c7 46 12 01 00    	mov    WORD PTR [esi+0x12],0x1
  501085:	e8 b6 fe ff ff       	call   0x500f40
  50108a:	83 c6 18             	add    esi,0x18
  50108d:	4d                   	dec    ebp
  50108e:	75 e2                	jne    0x501072
  501090:	5d                   	pop    ebp
  501091:	5e                   	pop    esi
  501092:	5f                   	pop    edi
  501093:	5b                   	pop    ebx
  501094:	c2 04 00             	ret    0x4
  501097:	cc                   	int3
  501098:	cc                   	int3
  501099:	cc                   	int3
  50109a:	cc                   	int3
  50109b:	cc                   	int3
  50109c:	cc                   	int3
  50109d:	cc                   	int3
  50109e:	cc                   	int3
  50109f:	cc                   	int3
  5010a0:	53                   	push   ebx
  5010a1:	56                   	push   esi
  5010a2:	8b 71 18             	mov    esi,DWORD PTR [ecx+0x18]
  5010a5:	57                   	push   edi
  5010a6:	8d 79 18             	lea    edi,[ecx+0x18]
  5010a9:	3b f7                	cmp    esi,edi
  5010ab:	74 2d                	je     0x5010da
  5010ad:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  5010b1:	85 db                	test   ebx,ebx
  5010b3:	74 11                	je     0x5010c6
  5010b5:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  5010b8:	50                   	push   eax
  5010b9:	53                   	push   ebx
  5010ba:	e8 61 fc f5 ff       	call   0x460d20
  5010bf:	83 c4 08             	add    esp,0x8
  5010c2:	85 c0                	test   eax,eax
  5010c4:	75 0e                	jne    0x5010d4
  5010c6:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  5010c9:	85 c0                	test   eax,eax
  5010cb:	74 15                	je     0x5010e2
  5010cd:	8b 46 2c             	mov    eax,DWORD PTR [esi+0x2c]
  5010d0:	85 c0                	test   eax,eax
  5010d2:	7f 0e                	jg     0x5010e2
  5010d4:	8b 36                	mov    esi,DWORD PTR [esi]
  5010d6:	3b f7                	cmp    esi,edi
  5010d8:	75 d7                	jne    0x5010b1
  5010da:	5f                   	pop    edi
  5010db:	5e                   	pop    esi
  5010dc:	33 c0                	xor    eax,eax
  5010de:	5b                   	pop    ebx
  5010df:	c2 04 00             	ret    0x4
  5010e2:	5f                   	pop    edi
  5010e3:	5e                   	pop    esi
  5010e4:	b8 01 00 00 00       	mov    eax,0x1
  5010e9:	5b                   	pop    ebx
  5010ea:	c2 04 00             	ret    0x4
  5010ed:	cc                   	int3
  5010ee:	cc                   	int3
  5010ef:	cc                   	int3
  5010f0:	53                   	push   ebx
  5010f1:	55                   	push   ebp
  5010f2:	8b d9                	mov    ebx,ecx
  5010f4:	8d 6b 18             	lea    ebp,[ebx+0x18]
  5010f7:	56                   	push   esi
  5010f8:	8b 75 00             	mov    esi,DWORD PTR [ebp+0x0]
  5010fb:	3b f5                	cmp    esi,ebp
  5010fd:	57                   	push   edi
  5010fe:	74 2a                	je     0x50112a
  501100:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  501103:	33 c0                	xor    eax,eax
  501105:	85 c9                	test   ecx,ecx
  501107:	7e 1b                	jle    0x501124
  501109:	8b 7e 24             	mov    edi,DWORD PTR [esi+0x24]
  50110c:	8d 64 24 00          	lea    esp,[esp+0x0]
  501110:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  501114:	39 4f 14             	cmp    DWORD PTR [edi+0x14],ecx
  501117:	74 1a                	je     0x501133
  501119:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  50111c:	40                   	inc    eax
  50111d:	83 c7 18             	add    edi,0x18
  501120:	3b c1                	cmp    eax,ecx
  501122:	7c ec                	jl     0x501110
  501124:	8b 36                	mov    esi,DWORD PTR [esi]
  501126:	3b f5                	cmp    esi,ebp
  501128:	75 d6                	jne    0x501100
  50112a:	5f                   	pop    edi
  50112b:	5e                   	pop    esi
  50112c:	5d                   	pop    ebp
  50112d:	32 c0                	xor    al,al
  50112f:	5b                   	pop    ebx
  501130:	c2 04 00             	ret    0x4
  501133:	8b 46 2c             	mov    eax,DWORD PTR [esi+0x2c]
  501136:	85 c0                	test   eax,eax
  501138:	74 05                	je     0x50113f
  50113a:	e8 e1 bb f5 ff       	call   0x45cd20
  50113f:	8b 03                	mov    eax,DWORD PTR [ebx]
  501141:	8b 57 14             	mov    edx,DWORD PTR [edi+0x14]
  501144:	48                   	dec    eax
  501145:	03 d0                	add    edx,eax
  501147:	56                   	push   esi
  501148:	f7 d0                	not    eax
  50114a:	23 d0                	and    edx,eax
  50114c:	57                   	push   edi
  50114d:	52                   	push   edx
  50114e:	ff 53 08             	call   DWORD PTR [ebx+0x8]
  501151:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  501155:	50                   	push   eax
  501156:	e8 75 96 23 00       	call   0x73a7d0
  50115b:	89 47 14             	mov    DWORD PTR [edi+0x14],eax
  50115e:	8b 0b                	mov    ecx,DWORD PTR [ebx]
  501160:	49                   	dec    ecx
  501161:	03 c1                	add    eax,ecx
  501163:	56                   	push   esi
  501164:	f7 d1                	not    ecx
  501166:	23 c1                	and    eax,ecx
  501168:	57                   	push   edi
  501169:	50                   	push   eax
  50116a:	ff 53 04             	call   DWORD PTR [ebx+0x4]
  50116d:	8b 06                	mov    eax,DWORD PTR [esi]
  50116f:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  501172:	89 01                	mov    DWORD PTR [ecx],eax
  501174:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  501177:	8b 45 00             	mov    eax,DWORD PTR [ebp+0x0]
  50117a:	83 c4 1c             	add    esp,0x1c
  50117d:	89 75 00             	mov    DWORD PTR [ebp+0x0],esi
  501180:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  501183:	5f                   	pop    edi
  501184:	89 6e 04             	mov    DWORD PTR [esi+0x4],ebp
  501187:	89 06                	mov    DWORD PTR [esi],eax
  501189:	5e                   	pop    esi
  50118a:	5d                   	pop    ebp
  50118b:	b0 01                	mov    al,0x1
  50118d:	5b                   	pop    ebx
  50118e:	c2 04 00             	ret    0x4
  501191:	cc                   	int3
  501192:	cc                   	int3
  501193:	cc                   	int3
  501194:	cc                   	int3
  501195:	cc                   	int3
  501196:	cc                   	int3
  501197:	cc                   	int3
  501198:	cc                   	int3
  501199:	cc                   	int3
  50119a:	cc                   	int3
  50119b:	cc                   	int3
  50119c:	cc                   	int3
  50119d:	cc                   	int3
  50119e:	cc                   	int3
  50119f:	cc                   	int3
  5011a0:	56                   	push   esi
  5011a1:	57                   	push   edi
  5011a2:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  5011a6:	57                   	push   edi
  5011a7:	8b f1                	mov    esi,ecx
  5011a9:	e8 f2 fe ff ff       	call   0x5010a0
  5011ae:	85 c0                	test   eax,eax
  5011b0:	74 1b                	je     0x5011cd
  5011b2:	6a 08                	push   0x8
  5011b4:	e8 47 bd 14 00       	call   0x64cf00
  5011b9:	83 c4 04             	add    esp,0x4
  5011bc:	e8 ef 14 16 00       	call   0x6626b0
  5011c1:	57                   	push   edi
  5011c2:	8b ce                	mov    ecx,esi
  5011c4:	e8 d7 fe ff ff       	call   0x5010a0
  5011c9:	85 c0                	test   eax,eax
  5011cb:	75 e5                	jne    0x5011b2
  5011cd:	5f                   	pop    edi
  5011ce:	5e                   	pop    esi
  5011cf:	c2 04 00             	ret    0x4
  5011d2:	cc                   	int3
  5011d3:	cc                   	int3
  5011d4:	cc                   	int3
  5011d5:	cc                   	int3
  5011d6:	cc                   	int3
  5011d7:	cc                   	int3
  5011d8:	cc                   	int3
  5011d9:	cc                   	int3
  5011da:	cc                   	int3
  5011db:	cc                   	int3
  5011dc:	cc                   	int3
  5011dd:	cc                   	int3
  5011de:	cc                   	int3
  5011df:	cc                   	int3
  5011e0:	8b c1                	mov    eax,ecx
  5011e2:	c3                   	ret
  5011e3:	cc                   	int3
  5011e4:	cc                   	int3
  5011e5:	cc                   	int3
  5011e6:	cc                   	int3
  5011e7:	cc                   	int3
  5011e8:	cc                   	int3
  5011e9:	cc                   	int3
  5011ea:	cc                   	int3
  5011eb:	cc                   	int3
  5011ec:	cc                   	int3
  5011ed:	cc                   	int3
  5011ee:	cc                   	int3
  5011ef:	cc                   	int3
  5011f0:	81 ec 28 04 00 00    	sub    esp,0x428
  5011f6:	33 c0                	xor    eax,eax
  5011f8:	89 04 24             	mov    DWORD PTR [esp],eax
  5011fb:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  5011ff:	89 44 24 08          	mov    DWORD PTR [esp+0x8],eax
  501203:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  501207:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  50120b:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  50120f:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  501213:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  501217:	56                   	push   esi
  501218:	8b b4 24 38 04 00 00 	mov    esi,DWORD PTR [esp+0x438]
  50121f:	8b 56 1c             	mov    edx,DWORD PTR [esi+0x1c]
  501222:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  501225:	89 44 24 24          	mov    DWORD PTR [esp+0x24],eax
  501229:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  50122d:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  501230:	89 54 24 08          	mov    DWORD PTR [esp+0x8],edx
  501234:	89 4c 24 04          	mov    DWORD PTR [esp+0x4],ecx
  501238:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  50123b:	8b 84 24 30 04 00 00 	mov    eax,DWORD PTR [esp+0x430]
  501242:	8d 54 24 04          	lea    edx,[esp+0x4]
  501246:	57                   	push   edi
  501247:	52                   	push   edx
  501248:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  50124c:	89 74 24 18          	mov    DWORD PTR [esp+0x18],esi
  501250:	ff 50 10             	call   DWORD PTR [eax+0x10]
  501253:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  501257:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  50125b:	8b 54 24 20          	mov    edx,DWORD PTR [esp+0x20]
  50125f:	89 46 3c             	mov    DWORD PTR [esi+0x3c],eax
  501262:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  501266:	89 4e 24             	mov    DWORD PTR [esi+0x24],ecx
  501269:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  50126d:	83 c4 04             	add    esp,0x4
  501270:	85 c0                	test   eax,eax
  501272:	89 56 28             	mov    DWORD PTR [esi+0x28],edx
  501275:	89 4e 40             	mov    DWORD PTR [esi+0x40],ecx
  501278:	74 7a                	je     0x5012f4
  50127a:	8b 54 24 28          	mov    edx,DWORD PTR [esp+0x28]
  50127e:	50                   	push   eax
  50127f:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  501282:	52                   	push   edx
  501283:	6a 00                	push   0x0
  501285:	6a 06                	push   0x6
  501287:	50                   	push   eax
  501288:	e8 a3 ea 15 00       	call   0x65fd30
  50128d:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  501290:	51                   	push   ecx
  501291:	8d 54 24 48          	lea    edx,[esp+0x48]
  501295:	68 00 9e 89 00       	push   0x899e00
  50129a:	52                   	push   edx
  50129b:	89 46 20             	mov    DWORD PTR [esi+0x20],eax
  50129e:	e8 1d 35 f6 ff       	call   0x4647c0
  5012a3:	66 8b 46 0c          	mov    ax,WORD PTR [esi+0xc]
  5012a7:	83 c4 20             	add    esp,0x20
  5012aa:	66 85 c0             	test   ax,ax
  5012ad:	bf 00 20 00 00       	mov    edi,0x2000
  5012b2:	74 24                	je     0x5012d8
  5012b4:	0f bf c0             	movsx  eax,ax
  5012b7:	50                   	push   eax
  5012b8:	e8 c3 2d f6 ff       	call   0x464080
  5012bd:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  5012c1:	83 c4 04             	add    esp,0x4
  5012c4:	3b c1                	cmp    eax,ecx
  5012c6:	7e 10                	jle    0x5012d8
  5012c8:	33 c9                	xor    ecx,ecx
  5012ca:	8a 4e 0c             	mov    cl,BYTE PTR [esi+0xc]
  5012cd:	83 e1 0f             	and    ecx,0xf
  5012d0:	81 c9 40 20 00 00    	or     ecx,0x2040
  5012d6:	8b f9                	mov    edi,ecx
  5012d8:	8b 4e 20             	mov    ecx,DWORD PTR [esi+0x20]
  5012db:	8d 54 24 30          	lea    edx,[esp+0x30]
  5012df:	52                   	push   edx
  5012e0:	57                   	push   edi
  5012e1:	e8 fa 98 14 00       	call   0x64abe0
  5012e6:	8b 4e 20             	mov    ecx,DWORD PTR [esi+0x20]
  5012e9:	56                   	push   esi
  5012ea:	68 a0 b5 4f 00       	push   0x4fb5a0
  5012ef:	e8 fc 03 16 00       	call   0x6616f0
  5012f4:	8b 46 20             	mov    eax,DWORD PTR [esi+0x20]
  5012f7:	85 c0                	test   eax,eax
  5012f9:	75 2c                	jne    0x501327
  5012fb:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  5012fe:	8b 78 08             	mov    edi,DWORD PTR [eax+0x8]
  501301:	53                   	push   ebx
  501302:	8b 58 0c             	mov    ebx,DWORD PTR [eax+0xc]
  501305:	50                   	push   eax
  501306:	c7 46 14 01 00 00 00 	mov    DWORD PTR [esi+0x14],0x1
  50130d:	e8 de 42 f6 ff       	call   0x4655f0
  501312:	83 c4 04             	add    esp,0x4
  501315:	85 ff                	test   edi,edi
  501317:	c7 46 10 00 00 00 00 	mov    DWORD PTR [esi+0x10],0x0
  50131e:	74 06                	je     0x501326
  501320:	53                   	push   ebx
  501321:	ff d7                	call   edi
  501323:	83 c4 04             	add    esp,0x4
  501326:	5b                   	pop    ebx
  501327:	5f                   	pop    edi
  501328:	5e                   	pop    esi
  501329:	81 c4 28 04 00 00    	add    esp,0x428
  50132f:	c3                   	ret
  501330:	c3                   	ret
  501331:	cc                   	int3
  501332:	cc                   	int3
  501333:	cc                   	int3
  501334:	cc                   	int3
  501335:	cc                   	int3
  501336:	cc                   	int3
  501337:	cc                   	int3
  501338:	cc                   	int3
  501339:	cc                   	int3
  50133a:	cc                   	int3
  50133b:	cc                   	int3
  50133c:	cc                   	int3
  50133d:	cc                   	int3
  50133e:	cc                   	int3
  50133f:	cc                   	int3
  501340:	51                   	push   ecx
  501341:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  501345:	33 d2                	xor    edx,edx
  501347:	3b c2                	cmp    eax,edx
  501349:	89 0c 24             	mov    DWORD PTR [esp],ecx
  50134c:	75 05                	jne    0x501353
  50134e:	39 51 24             	cmp    DWORD PTR [ecx+0x24],edx
  501351:	74 70                	je     0x5013c3
  501353:	53                   	push   ebx
  501354:	55                   	push   ebp
  501355:	56                   	push   esi
  501356:	89 51 24             	mov    DWORD PTR [ecx+0x24],edx
  501359:	89 54 24 14          	mov    DWORD PTR [esp+0x14],edx
  50135d:	8d 41 18             	lea    eax,[ecx+0x18]
  501360:	57                   	push   edi
  501361:	8b 30                	mov    esi,DWORD PTR [eax]
  501363:	3b f0                	cmp    esi,eax
  501365:	74 4e                	je     0x5013b5
  501367:	83 fa 01             	cmp    edx,0x1
  50136a:	75 40                	jne    0x5013ac
  50136c:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  50136f:	8b 69 28             	mov    ebp,DWORD PTR [ecx+0x28]
  501372:	33 db                	xor    ebx,ebx
  501374:	85 c0                	test   eax,eax
  501376:	7e 34                	jle    0x5013ac
  501378:	33 ff                	xor    edi,edi
  50137a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  501380:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  501383:	8b 54 38 14          	mov    edx,DWORD PTR [eax+edi*1+0x14]
  501387:	03 c7                	add    eax,edi
  501389:	85 d2                	test   edx,edx
  50138b:	74 10                	je     0x50139d
  50138d:	85 ed                	test   ebp,ebp
  50138f:	74 0c                	je     0x50139d
  501391:	8b 00                	mov    eax,DWORD PTR [eax]
  501393:	50                   	push   eax
  501394:	ff d5                	call   ebp
  501396:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  50139a:	83 c4 04             	add    esp,0x4
  50139d:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  5013a0:	43                   	inc    ebx
  5013a1:	83 c7 18             	add    edi,0x18
  5013a4:	3b d8                	cmp    ebx,eax
  5013a6:	7c d8                	jl     0x501380
  5013a8:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  5013ac:	8b 36                	mov    esi,DWORD PTR [esi]
  5013ae:	8d 41 18             	lea    eax,[ecx+0x18]
  5013b1:	3b f0                	cmp    esi,eax
  5013b3:	75 b2                	jne    0x501367
  5013b5:	42                   	inc    edx
  5013b6:	83 fa 02             	cmp    edx,0x2
  5013b9:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  5013bd:	7c a2                	jl     0x501361
  5013bf:	5f                   	pop    edi
  5013c0:	5e                   	pop    esi
  5013c1:	5d                   	pop    ebp
  5013c2:	5b                   	pop    ebx
  5013c3:	59                   	pop    ecx
  5013c4:	c2 04 00             	ret    0x4
  5013c7:	cc                   	int3
  5013c8:	cc                   	int3
  5013c9:	cc                   	int3
  5013ca:	cc                   	int3
  5013cb:	cc                   	int3
  5013cc:	cc                   	int3
  5013cd:	cc                   	int3
  5013ce:	cc                   	int3
  5013cf:	cc                   	int3
  5013d0:	8b c1                	mov    eax,ecx
  5013d2:	33 c9                	xor    ecx,ecx
  5013d4:	89 08                	mov    DWORD PTR [eax],ecx
  5013d6:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5013d9:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  5013dc:	c3                   	ret
  5013dd:	cc                   	int3
  5013de:	cc                   	int3
  5013df:	cc                   	int3
  5013e0:	51                   	push   ecx
  5013e1:	53                   	push   ebx
  5013e2:	55                   	push   ebp
  5013e3:	56                   	push   esi
  5013e4:	57                   	push   edi
  5013e5:	bf 60 4b 91 00       	mov    edi,0x914b60
  5013ea:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5013f0:	83 3f 00             	cmp    DWORD PTR [edi],0x0
  5013f3:	74 64                	je     0x501459
  5013f5:	33 ed                	xor    ebp,ebp
  5013f7:	66 39 6f 04          	cmp    WORD PTR [edi+0x4],bp
  5013fb:	7e 5c                	jle    0x501459
  5013fd:	33 db                	xor    ebx,ebx
  5013ff:	89 5c 24 10          	mov    DWORD PTR [esp+0x10],ebx
  501403:	8b 07                	mov    eax,DWORD PTR [edi]
  501405:	8b 4c 03 08          	mov    ecx,DWORD PTR [ebx+eax*1+0x8]
  501409:	8d 5c 03 08          	lea    ebx,[ebx+eax*1+0x8]
  50140d:	3b 0d b0 60 91 00    	cmp    ecx,DWORD PTR ds:0x9160b0
  501413:	72 2c                	jb     0x501441
  501415:	3b 0d b4 60 91 00    	cmp    ecx,DWORD PTR ds:0x9160b4
  50141b:	73 24                	jae    0x501441
  50141d:	8b 35 b8 60 91 00    	mov    esi,DWORD PTR ds:0x9160b8
  501423:	33 d2                	xor    edx,edx
  501425:	85 f6                	test   esi,esi
  501427:	7e 18                	jle    0x501441
  501429:	b8 bc 60 91 00       	mov    eax,0x9160bc
  50142e:	8b ff                	mov    edi,edi
  501430:	3b 08                	cmp    ecx,DWORD PTR [eax]
  501432:	72 05                	jb     0x501439
  501434:	3b 48 04             	cmp    ecx,DWORD PTR [eax+0x4]
  501437:	72 31                	jb     0x50146a
  501439:	42                   	inc    edx
  50143a:	83 c0 0c             	add    eax,0xc
  50143d:	3b d6                	cmp    edx,esi
  50143f:	7c ef                	jl     0x501430
  501441:	8b c1                	mov    eax,ecx
  501443:	89 03                	mov    DWORD PTR [ebx],eax
  501445:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  501449:	0f bf 4f 04          	movsx  ecx,WORD PTR [edi+0x4]
  50144d:	45                   	inc    ebp
  50144e:	83 c3 0c             	add    ebx,0xc
  501451:	3b e9                	cmp    ebp,ecx
  501453:	89 5c 24 10          	mov    DWORD PTR [esp+0x10],ebx
  501457:	7c aa                	jl     0x501403
  501459:	83 c7 08             	add    edi,0x8
  50145c:	81 ff 10 51 91 00    	cmp    edi,0x915110
  501462:	7c 8c                	jl     0x5013f0
  501464:	5f                   	pop    edi
  501465:	5e                   	pop    esi
  501466:	5d                   	pop    ebp
  501467:	5b                   	pop    ebx
  501468:	59                   	pop    ecx
  501469:	c3                   	ret
  50146a:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50146d:	03 c1                	add    eax,ecx
  50146f:	eb d2                	jmp    0x501443
  501471:	cc                   	int3
  501472:	cc                   	int3
  501473:	cc                   	int3
  501474:	cc                   	int3
  501475:	cc                   	int3
  501476:	cc                   	int3
  501477:	cc                   	int3
  501478:	cc                   	int3
  501479:	cc                   	int3
  50147a:	cc                   	int3
  50147b:	cc                   	int3
  50147c:	cc                   	int3
  50147d:	cc                   	int3
  50147e:	cc                   	int3
  50147f:	cc                   	int3
  501480:	8b d1                	mov    edx,ecx
  501482:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  501485:	56                   	push   esi
  501486:	33 f6                	xor    esi,esi
  501488:	3b c6                	cmp    eax,esi
  50148a:	75 05                	jne    0x501491
  50148c:	39 72 0c             	cmp    DWORD PTR [edx+0xc],esi
  50148f:	74 0a                	je     0x50149b
  501491:	8b 02                	mov    eax,DWORD PTR [edx]
  501493:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  501496:	89 01                	mov    DWORD PTR [ecx],eax
  501498:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50149b:	8b 42 10             	mov    eax,DWORD PTR [edx+0x10]
  50149e:	3b c6                	cmp    eax,esi
  5014a0:	89 72 0c             	mov    DWORD PTR [edx+0xc],esi
  5014a3:	89 72 08             	mov    DWORD PTR [edx+0x8],esi
  5014a6:	74 09                	je     0x5014b1
  5014a8:	50                   	push   eax
  5014a9:	e8 a2 a1 ff ff       	call   0x4fb650
  5014ae:	83 c4 04             	add    esp,0x4
  5014b1:	89 72 10             	mov    DWORD PTR [edx+0x10],esi
  5014b4:	89 72 14             	mov    DWORD PTR [edx+0x14],esi
  5014b7:	5e                   	pop    esi
  5014b8:	c3                   	ret
  5014b9:	cc                   	int3
  5014ba:	cc                   	int3
  5014bb:	cc                   	int3
  5014bc:	cc                   	int3
  5014bd:	cc                   	int3
  5014be:	cc                   	int3
  5014bf:	cc                   	int3
  5014c0:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  5014c3:	85 c0                	test   eax,eax
  5014c5:	74 51                	je     0x501518
  5014c7:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  5014ca:	56                   	push   esi
  5014cb:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  5014cf:	3b f0                	cmp    esi,eax
  5014d1:	74 44                	je     0x501517
  5014d3:	85 f6                	test   esi,esi
  5014d5:	8b 01                	mov    eax,DWORD PTR [ecx]
  5014d7:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  5014da:	89 02                	mov    DWORD PTR [edx],eax
  5014dc:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  5014df:	74 1d                	je     0x5014fe
  5014e1:	8b 96 8c 00 00 00    	mov    edx,DWORD PTR [esi+0x8c]
  5014e7:	8d 86 88 00 00 00    	lea    eax,[esi+0x88]
  5014ed:	89 0a                	mov    DWORD PTR [edx],ecx
  5014ef:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5014f2:	89 71 0c             	mov    DWORD PTR [ecx+0xc],esi
  5014f5:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5014f8:	89 01                	mov    DWORD PTR [ecx],eax
  5014fa:	5e                   	pop    esi
  5014fb:	c2 04 00             	ret    0x4
  5014fe:	a1 04 74 91 00       	mov    eax,ds:0x917404
  501503:	89 08                	mov    DWORD PTR [eax],ecx
  501505:	89 0d 04 74 91 00    	mov    DWORD PTR ds:0x917404,ecx
  50150b:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50150e:	c7 01 00 74 91 00    	mov    DWORD PTR [ecx],0x917400
  501514:	89 71 0c             	mov    DWORD PTR [ecx+0xc],esi
  501517:	5e                   	pop    esi
  501518:	c2 04 00             	ret    0x4
  50151b:	cc                   	int3
  50151c:	cc                   	int3
  50151d:	cc                   	int3
  50151e:	cc                   	int3
  50151f:	cc                   	int3
  501520:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  501523:	85 c0                	test   eax,eax
  501525:	74 0a                	je     0x501531
  501527:	8b 01                	mov    eax,DWORD PTR [ecx]
  501529:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50152c:	89 02                	mov    DWORD PTR [edx],eax
  50152e:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  501531:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  501534:	85 c0                	test   eax,eax
  501536:	c7 41 0c 00 00 00 00 	mov    DWORD PTR [ecx+0xc],0x0
  50153d:	74 16                	je     0x501555
  50153f:	a1 04 74 91 00       	mov    eax,ds:0x917404
  501544:	89 08                	mov    DWORD PTR [eax],ecx
  501546:	89 0d 04 74 91 00    	mov    DWORD PTR ds:0x917404,ecx
  50154c:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50154f:	c7 01 00 74 91 00    	mov    DWORD PTR [ecx],0x917400
  501555:	c3                   	ret
  501556:	cc                   	int3
  501557:	cc                   	int3
  501558:	cc                   	int3
  501559:	cc                   	int3
  50155a:	cc                   	int3
  50155b:	cc                   	int3
  50155c:	cc                   	int3
  50155d:	cc                   	int3
  50155e:	cc                   	int3
  50155f:	cc                   	int3
  501560:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  501563:	85 c9                	test   ecx,ecx
  501565:	74 05                	je     0x50156c
  501567:	e9 14 d0 1b 00       	jmp    0x6be580
  50156c:	c2 04 00             	ret    0x4
  50156f:	cc                   	int3
  501570:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  501573:	33 c9                	xor    ecx,ecx
  501575:	83 ec 0c             	sub    esp,0xc
  501578:	3b c1                	cmp    eax,ecx
  50157a:	74 4d                	je     0x5015c9
  50157c:	8b 48 30             	mov    ecx,DWORD PTR [eax+0x30]
  50157f:	d9 40 24             	fld    DWORD PTR [eax+0x24]
  501582:	8b 50 34             	mov    edx,DWORD PTR [eax+0x34]
  501585:	d9 40 28             	fld    DWORD PTR [eax+0x28]
  501588:	89 0c 24             	mov    DWORD PTR [esp],ecx
  50158b:	d9 c9                	fxch   st(1)
  50158d:	8b 48 38             	mov    ecx,DWORD PTR [eax+0x38]
  501590:	89 54 24 04          	mov    DWORD PTR [esp+0x4],edx
  501594:	8b 50 20             	mov    edx,DWORD PTR [eax+0x20]
  501597:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50159b:	d9 58 04             	fstp   DWORD PTR [eax+0x4]
  50159e:	89 10                	mov    DWORD PTR [eax],edx
  5015a0:	89 4c 24 08          	mov    DWORD PTR [esp+0x8],ecx
  5015a4:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5015a8:	d9 58 08             	fstp   DWORD PTR [eax+0x8]
  5015ab:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5015af:	d9 04 24             	fld    DWORD PTR [esp]
  5015b2:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5015b6:	d9 18                	fstp   DWORD PTR [eax]
  5015b8:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5015bb:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  5015be:	b8 01 00 00 00       	mov    eax,0x1
  5015c3:	83 c4 0c             	add    esp,0xc
  5015c6:	c2 08 00             	ret    0x8
  5015c9:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  5015cd:	89 08                	mov    DWORD PTR [eax],ecx
  5015cf:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5015d2:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  5015d5:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5015d9:	89 08                	mov    DWORD PTR [eax],ecx
  5015db:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5015de:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  5015e1:	33 c0                	xor    eax,eax
  5015e3:	83 c4 0c             	add    esp,0xc
  5015e6:	c2 08 00             	ret    0x8
  5015e9:	cc                   	int3
  5015ea:	cc                   	int3
  5015eb:	cc                   	int3
  5015ec:	cc                   	int3
  5015ed:	cc                   	int3
  5015ee:	cc                   	int3
  5015ef:	cc                   	int3
  5015f0:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  5015f3:	33 d2                	xor    edx,edx
  5015f5:	3b ca                	cmp    ecx,edx
  5015f7:	74 17                	je     0x501610
  5015f9:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  5015fd:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  501601:	50                   	push   eax
  501602:	52                   	push   edx
  501603:	e8 38 a3 ff ff       	call   0x4fb940
  501608:	b8 01 00 00 00       	mov    eax,0x1
  50160d:	c2 08 00             	ret    0x8
  501610:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501614:	89 10                	mov    DWORD PTR [eax],edx
  501616:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  501619:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  50161c:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  50161f:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  501623:	89 10                	mov    DWORD PTR [eax],edx
  501625:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  501628:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  50162b:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  50162e:	33 c0                	xor    eax,eax
  501630:	c2 08 00             	ret    0x8
  501633:	cc                   	int3
  501634:	cc                   	int3
  501635:	cc                   	int3
  501636:	cc                   	int3
  501637:	cc                   	int3
  501638:	cc                   	int3
  501639:	cc                   	int3
  50163a:	cc                   	int3
  50163b:	cc                   	int3
  50163c:	cc                   	int3
  50163d:	cc                   	int3
  50163e:	cc                   	int3
  50163f:	cc                   	int3
  501640:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  501643:	85 c9                	test   ecx,ecx
  501645:	74 27                	je     0x50166e
  501647:	56                   	push   esi
  501648:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  50164c:	85 f6                	test   esi,esi
  50164e:	74 1d                	je     0x50166d
  501650:	8b 41 3c             	mov    eax,DWORD PTR [ecx+0x3c]
  501653:	0f be 49 1a          	movsx  ecx,BYTE PTR [ecx+0x1a]
  501657:	85 c9                	test   ecx,ecx
  501659:	7e 12                	jle    0x50166d
  50165b:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50165f:	90                   	nop
  501660:	39 10                	cmp    DWORD PTR [eax],edx
  501662:	75 03                	jne    0x501667
  501664:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  501667:	83 c0 08             	add    eax,0x8
  50166a:	49                   	dec    ecx
  50166b:	75 f3                	jne    0x501660
  50166d:	5e                   	pop    esi
  50166e:	c2 08 00             	ret    0x8
  501671:	cc                   	int3
  501672:	cc                   	int3
  501673:	cc                   	int3
  501674:	cc                   	int3
  501675:	cc                   	int3
  501676:	cc                   	int3
  501677:	cc                   	int3
  501678:	cc                   	int3
  501679:	cc                   	int3
  50167a:	cc                   	int3
  50167b:	cc                   	int3
  50167c:	cc                   	int3
  50167d:	cc                   	int3
  50167e:	cc                   	int3
  50167f:	cc                   	int3
  501680:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  501683:	85 c0                	test   eax,eax
  501685:	74 36                	je     0x5016bd
  501687:	8b 88 80 00 00 00    	mov    ecx,DWORD PTR [eax+0x80]
  50168d:	85 c9                	test   ecx,ecx
  50168f:	0f be 40 1b          	movsx  eax,BYTE PTR [eax+0x1b]
  501693:	74 28                	je     0x5016bd
  501695:	85 c0                	test   eax,eax
  501697:	74 24                	je     0x5016bd
  501699:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  50169d:	85 d2                	test   edx,edx
  50169f:	74 17                	je     0x5016b8
  5016a1:	3b d1                	cmp    edx,ecx
  5016a3:	72 18                	jb     0x5016bd
  5016a5:	8d 44 80 fb          	lea    eax,[eax+eax*4-0x5]
  5016a9:	c1 e0 04             	shl    eax,0x4
  5016ac:	03 c1                	add    eax,ecx
  5016ae:	3b d0                	cmp    edx,eax
  5016b0:	73 0b                	jae    0x5016bd
  5016b2:	8d 42 50             	lea    eax,[edx+0x50]
  5016b5:	c2 04 00             	ret    0x4
  5016b8:	8b c1                	mov    eax,ecx
  5016ba:	c2 04 00             	ret    0x4
  5016bd:	33 c0                	xor    eax,eax
  5016bf:	c2 04 00             	ret    0x4
  5016c2:	cc                   	int3
  5016c3:	cc                   	int3
  5016c4:	cc                   	int3
  5016c5:	cc                   	int3
  5016c6:	cc                   	int3
  5016c7:	cc                   	int3
  5016c8:	cc                   	int3
  5016c9:	cc                   	int3
  5016ca:	cc                   	int3
  5016cb:	cc                   	int3
  5016cc:	cc                   	int3
  5016cd:	cc                   	int3
  5016ce:	cc                   	int3
  5016cf:	cc                   	int3
  5016d0:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  5016d3:	85 c9                	test   ecx,ecx
  5016d5:	74 05                	je     0x5016dc
  5016d7:	e9 e4 a3 ff ff       	jmp    0x4fbac0
  5016dc:	33 c0                	xor    eax,eax
  5016de:	c2 04 00             	ret    0x4
  5016e1:	cc                   	int3
  5016e2:	cc                   	int3
  5016e3:	cc                   	int3
  5016e4:	cc                   	int3
  5016e5:	cc                   	int3
  5016e6:	cc                   	int3
  5016e7:	cc                   	int3
  5016e8:	cc                   	int3
  5016e9:	cc                   	int3
  5016ea:	cc                   	int3
  5016eb:	cc                   	int3
  5016ec:	cc                   	int3
  5016ed:	cc                   	int3
  5016ee:	cc                   	int3
  5016ef:	cc                   	int3
  5016f0:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5016f4:	8b 81 88 00 00 00    	mov    eax,DWORD PTR [ecx+0x88]
  5016fa:	81 c1 88 00 00 00    	add    ecx,0x88
  501700:	3b c1                	cmp    eax,ecx
  501702:	56                   	push   esi
  501703:	74 18                	je     0x50171d
  501705:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  501709:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  501710:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  501713:	39 16                	cmp    DWORD PTR [esi],edx
  501715:	74 08                	je     0x50171f
  501717:	8b 00                	mov    eax,DWORD PTR [eax]
  501719:	3b c1                	cmp    eax,ecx
  50171b:	75 f3                	jne    0x501710
  50171d:	33 c0                	xor    eax,eax
  50171f:	5e                   	pop    esi
  501720:	c3                   	ret
  501721:	cc                   	int3
  501722:	cc                   	int3
  501723:	cc                   	int3
  501724:	cc                   	int3
  501725:	cc                   	int3
  501726:	cc                   	int3
  501727:	cc                   	int3
  501728:	cc                   	int3
  501729:	cc                   	int3
  50172a:	cc                   	int3
  50172b:	cc                   	int3
  50172c:	cc                   	int3
  50172d:	cc                   	int3
  50172e:	cc                   	int3
  50172f:	cc                   	int3
  501730:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  501734:	8b 81 80 00 00 00    	mov    eax,DWORD PTR [ecx+0x80]
  50173a:	81 c1 80 00 00 00    	add    ecx,0x80
  501740:	3b c1                	cmp    eax,ecx
  501742:	74 0f                	je     0x501753
  501744:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  501748:	3b 50 08             	cmp    edx,DWORD PTR [eax+0x8]
  50174b:	74 08                	je     0x501755
  50174d:	8b 00                	mov    eax,DWORD PTR [eax]
  50174f:	3b c1                	cmp    eax,ecx
  501751:	75 f5                	jne    0x501748
  501753:	33 c0                	xor    eax,eax
  501755:	c3                   	ret
  501756:	cc                   	int3
  501757:	cc                   	int3
  501758:	cc                   	int3
  501759:	cc                   	int3
  50175a:	cc                   	int3
  50175b:	cc                   	int3
  50175c:	cc                   	int3
  50175d:	cc                   	int3
  50175e:	cc                   	int3
  50175f:	cc                   	int3
  501760:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501764:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  501767:	53                   	push   ebx
  501768:	56                   	push   esi
  501769:	57                   	push   edi
  50176a:	8d 78 08             	lea    edi,[eax+0x8]
  50176d:	8d 5c 01 08          	lea    ebx,[ecx+eax*1+0x8]
  501771:	33 f6                	xor    esi,esi
  501773:	3b fb                	cmp    edi,ebx
  501775:	73 6d                	jae    0x5017e4
  501777:	8b 07                	mov    eax,DWORD PTR [edi]
  501779:	3d 02 40 13 00       	cmp    eax,0x134002
  50177e:	75 21                	jne    0x5017a1
  501780:	a1 d4 a0 91 00       	mov    eax,ds:0x91a0d4
  501785:	8d 77 08             	lea    esi,[edi+0x8]
  501788:	89 30                	mov    DWORD PTR [eax],esi
  50178a:	89 35 d4 a0 91 00    	mov    DWORD PTR ds:0x91a0d4,esi
  501790:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  501793:	c7 06 d0 a0 91 00    	mov    DWORD PTR [esi],0x91a0d0
  501799:	ff 05 80 51 91 00    	inc    DWORD PTR ds:0x915180
  50179f:	eb 2e                	jmp    0x5017cf
  5017a1:	3d 03 40 13 00       	cmp    eax,0x134003
  5017a6:	75 08                	jne    0x5017b0
  5017a8:	8d 57 08             	lea    edx,[edi+0x8]
  5017ab:	89 56 74             	mov    DWORD PTR [esi+0x74],edx
  5017ae:	eb 1f                	jmp    0x5017cf
  5017b0:	3d 04 40 13 00       	cmp    eax,0x134004
  5017b5:	75 08                	jne    0x5017bf
  5017b7:	8d 47 08             	lea    eax,[edi+0x8]
  5017ba:	89 46 78             	mov    DWORD PTR [esi+0x78],eax
  5017bd:	eb 10                	jmp    0x5017cf
  5017bf:	3d 08 40 13 80       	cmp    eax,0x80134008
  5017c4:	75 09                	jne    0x5017cf
  5017c6:	57                   	push   edi
  5017c7:	e8 94 cc 1b 00       	call   0x6be460
  5017cc:	83 c4 04             	add    esp,0x4
  5017cf:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  5017d2:	8d 7c 0f 08          	lea    edi,[edi+ecx*1+0x8]
  5017d6:	3b fb                	cmp    edi,ebx
  5017d8:	72 9d                	jb     0x501777
  5017da:	85 f6                	test   esi,esi
  5017dc:	74 06                	je     0x5017e4
  5017de:	66 c7 46 72 01 00    	mov    WORD PTR [esi+0x72],0x1
  5017e4:	8d 86 80 00 00 00    	lea    eax,[esi+0x80]
  5017ea:	89 00                	mov    DWORD PTR [eax],eax
  5017ec:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  5017ef:	8d 86 88 00 00 00    	lea    eax,[esi+0x88]
  5017f5:	5f                   	pop    edi
  5017f6:	89 00                	mov    DWORD PTR [eax],eax
  5017f8:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  5017fb:	8b c6                	mov    eax,esi
  5017fd:	5e                   	pop    esi
  5017fe:	5b                   	pop    ebx
  5017ff:	c3                   	ret
  501800:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  501804:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  501808:	50                   	push   eax
  501809:	51                   	push   ecx
  50180a:	b9 60 a0 91 00       	mov    ecx,0x91a060
  50180f:	e8 ac f7 ff ff       	call   0x500fc0
  501814:	c3                   	ret
  501815:	cc                   	int3
  501816:	cc                   	int3
  501817:	cc                   	int3
  501818:	cc                   	int3
  501819:	cc                   	int3
  50181a:	cc                   	int3
  50181b:	cc                   	int3
  50181c:	cc                   	int3
  50181d:	cc                   	int3
  50181e:	cc                   	int3
  50181f:	cc                   	int3
  501820:	56                   	push   esi
  501821:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  501825:	56                   	push   esi
  501826:	b9 60 a0 91 00       	mov    ecx,0x91a060
  50182b:	e8 70 f8 ff ff       	call   0x5010a0
  501830:	85 c0                	test   eax,eax
  501832:	74 1e                	je     0x501852
  501834:	6a 08                	push   0x8
  501836:	e8 c5 b6 14 00       	call   0x64cf00
  50183b:	83 c4 04             	add    esp,0x4
  50183e:	e8 6d 0e 16 00       	call   0x6626b0
  501843:	56                   	push   esi
  501844:	b9 60 a0 91 00       	mov    ecx,0x91a060
  501849:	e8 52 f8 ff ff       	call   0x5010a0
  50184e:	85 c0                	test   eax,eax
  501850:	75 e2                	jne    0x501834
  501852:	5e                   	pop    esi
  501853:	c3                   	ret
  501854:	cc                   	int3
  501855:	cc                   	int3
  501856:	cc                   	int3
  501857:	cc                   	int3
  501858:	cc                   	int3
  501859:	cc                   	int3
  50185a:	cc                   	int3
  50185b:	cc                   	int3
  50185c:	cc                   	int3
  50185d:	cc                   	int3
  50185e:	cc                   	int3
  50185f:	cc                   	int3
  501860:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501864:	50                   	push   eax
  501865:	b9 60 a0 91 00       	mov    ecx,0x91a060
  50186a:	e8 31 f8 ff ff       	call   0x5010a0
  50186f:	c3                   	ret
  501870:	56                   	push   esi
  501871:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  501875:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  501878:	85 c0                	test   eax,eax
  50187a:	57                   	push   edi
  50187b:	8b 7e 04             	mov    edi,DWORD PTR [esi+0x4]
  50187e:	75 09                	jne    0x501889
  501880:	57                   	push   edi
  501881:	e8 fa 90 14 00       	call   0x64a980
  501886:	83 c4 04             	add    esp,0x4
  501889:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50188c:	8d 4c 38 08          	lea    ecx,[eax+edi*1+0x8]
  501890:	51                   	push   ecx
  501891:	8d 57 08             	lea    edx,[edi+0x8]
  501894:	52                   	push   edx
  501895:	e8 f6 90 14 00       	call   0x64a990
  50189a:	57                   	push   edi
  50189b:	e8 c0 fe ff ff       	call   0x501760
  5018a0:	8b 48 78             	mov    ecx,DWORD PTR [eax+0x78]
  5018a3:	89 4e 10             	mov    DWORD PTR [esi+0x10],ecx
  5018a6:	8b 50 0c             	mov    edx,DWORD PTR [eax+0xc]
  5018a9:	89 56 14             	mov    DWORD PTR [esi+0x14],edx
  5018ac:	89 46 18             	mov    DWORD PTR [esi+0x18],eax
  5018af:	8b 48 6c             	mov    ecx,DWORD PTR [eax+0x6c]
  5018b2:	83 c4 0c             	add    esp,0xc
  5018b5:	85 c9                	test   ecx,ecx
  5018b7:	74 0c                	je     0x5018c5
  5018b9:	8b 48 68             	mov    ecx,DWORD PTR [eax+0x68]
  5018bc:	89 4e 20             	mov    DWORD PTR [esi+0x20],ecx
  5018bf:	8b 50 6c             	mov    edx,DWORD PTR [eax+0x6c]
  5018c2:	89 56 24             	mov    DWORD PTR [esi+0x24],edx
  5018c5:	5f                   	pop    edi
  5018c6:	5e                   	pop    esi
  5018c7:	c3                   	ret
  5018c8:	cc                   	int3
  5018c9:	cc                   	int3
  5018ca:	cc                   	int3
  5018cb:	cc                   	int3
  5018cc:	cc                   	int3
  5018cd:	cc                   	int3
  5018ce:	cc                   	int3
  5018cf:	cc                   	int3
  5018d0:	a1 d0 a0 91 00       	mov    eax,ds:0x91a0d0
  5018d5:	3d d0 a0 91 00       	cmp    eax,0x91a0d0
  5018da:	74 0d                	je     0x5018e9
  5018dc:	8d 64 24 00          	lea    esp,[esp+0x0]
  5018e0:	8b 00                	mov    eax,DWORD PTR [eax]
  5018e2:	3d d0 a0 91 00       	cmp    eax,0x91a0d0
  5018e7:	75 f7                	jne    0x5018e0
  5018e9:	c3                   	ret
  5018ea:	cc                   	int3
  5018eb:	cc                   	int3
  5018ec:	cc                   	int3
  5018ed:	cc                   	int3
  5018ee:	cc                   	int3
  5018ef:	cc                   	int3
  5018f0:	57                   	push   edi
  5018f1:	8b 7c 24 08          	mov    edi,DWORD PTR [esp+0x8]
  5018f5:	8b c7                	mov    eax,edi
  5018f7:	25 ff 1f 00 00       	and    eax,0x1fff
  5018fc:	8a 88 dc 75 91 00    	mov    cl,BYTE PTR [eax+0x9175dc]
  501902:	84 c9                	test   cl,cl
  501904:	75 04                	jne    0x50190a
  501906:	33 c0                	xor    eax,eax
  501908:	5f                   	pop    edi
  501909:	c3                   	ret
  50190a:	53                   	push   ebx
  50190b:	55                   	push   ebp
  50190c:	e8 2f b5 f5 ff       	call   0x45ce40
  501911:	8b e8                	mov    ebp,eax
  501913:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  501917:	33 db                	xor    ebx,ebx
  501919:	85 c0                	test   eax,eax
  50191b:	74 1d                	je     0x50193a
  50191d:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  501920:	8b 50 74             	mov    edx,DWORD PTR [eax+0x74]
  501923:	6a 08                	push   0x8
  501925:	53                   	push   ebx
  501926:	51                   	push   ecx
  501927:	52                   	push   edx
  501928:	57                   	push   edi
  501929:	e8 e2 98 ff ff       	call   0x4fb210
  50192e:	83 c4 14             	add    esp,0x14
  501931:	85 c0                	test   eax,eax
  501933:	74 70                	je     0x5019a5
  501935:	8b 58 04             	mov    ebx,DWORD PTR [eax+0x4]
  501938:	eb 6b                	jmp    0x5019a5
  50193a:	56                   	push   esi
  50193b:	8b 35 d0 a0 91 00    	mov    esi,DWORD PTR ds:0x91a0d0
  501941:	81 fe d0 a0 91 00    	cmp    esi,0x91a0d0
  501947:	74 5b                	je     0x5019a4
  501949:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  501950:	85 f6                	test   esi,esi
  501952:	74 20                	je     0x501974
  501954:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  501957:	8b 4e 74             	mov    ecx,DWORD PTR [esi+0x74]
  50195a:	6a 08                	push   0x8
  50195c:	6a 00                	push   0x0
  50195e:	50                   	push   eax
  50195f:	51                   	push   ecx
  501960:	57                   	push   edi
  501961:	e8 aa 98 ff ff       	call   0x4fb210
  501966:	83 c4 14             	add    esp,0x14
  501969:	85 c0                	test   eax,eax
  50196b:	74 07                	je     0x501974
  50196d:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  501970:	85 c9                	test   ecx,ecx
  501972:	75 0c                	jne    0x501980
  501974:	8b 36                	mov    esi,DWORD PTR [esi]
  501976:	81 fe d0 a0 91 00    	cmp    esi,0x91a0d0
  50197c:	75 d2                	jne    0x501950
  50197e:	eb 24                	jmp    0x5019a4
  501980:	8b 58 04             	mov    ebx,DWORD PTR [eax+0x4]
  501983:	8b 06                	mov    eax,DWORD PTR [esi]
  501985:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  501988:	89 01                	mov    DWORD PTR [ecx],eax
  50198a:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50198d:	a1 d0 a0 91 00       	mov    eax,ds:0x91a0d0
  501992:	89 35 d0 a0 91 00    	mov    DWORD PTR ds:0x91a0d0,esi
  501998:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50199b:	c7 46 04 d0 a0 91 00 	mov    DWORD PTR [esi+0x4],0x91a0d0
  5019a2:	89 06                	mov    DWORD PTR [esi],eax
  5019a4:	5e                   	pop    esi
  5019a5:	e8 96 b4 f5 ff       	call   0x45ce40
  5019aa:	50                   	push   eax
  5019ab:	55                   	push   ebp
  5019ac:	e8 bf b4 f5 ff       	call   0x45ce70
  5019b1:	d8 05 f0 5f 91 00    	fadd   DWORD PTR ds:0x915ff0
  5019b7:	83 c4 08             	add    esp,0x8
  5019ba:	5d                   	pop    ebp
  5019bb:	8b c3                	mov    eax,ebx
  5019bd:	d9 1d f0 5f 91 00    	fstp   DWORD PTR ds:0x915ff0
  5019c3:	5b                   	pop    ebx
  5019c4:	5f                   	pop    edi
  5019c5:	c3                   	ret
  5019c6:	cc                   	int3
  5019c7:	cc                   	int3
  5019c8:	cc                   	int3
  5019c9:	cc                   	int3
  5019ca:	cc                   	int3
  5019cb:	cc                   	int3
  5019cc:	cc                   	int3
  5019cd:	cc                   	int3
  5019ce:	cc                   	int3
  5019cf:	cc                   	int3
  5019d0:	8b c1                	mov    eax,ecx
  5019d2:	33 c9                	xor    ecx,ecx
  5019d4:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  5019d7:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  5019da:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  5019dd:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  5019e0:	89 48 18             	mov    DWORD PTR [eax+0x18],ecx
  5019e3:	89 48 1c             	mov    DWORD PTR [eax+0x1c],ecx
  5019e6:	c3                   	ret
  5019e7:	cc                   	int3
  5019e8:	cc                   	int3
  5019e9:	cc                   	int3
  5019ea:	cc                   	int3
  5019eb:	cc                   	int3
  5019ec:	cc                   	int3
  5019ed:	cc                   	int3
  5019ee:	cc                   	int3
  5019ef:	cc                   	int3
  5019f0:	8b c1                	mov    eax,ecx
  5019f2:	c3                   	ret
  5019f3:	cc                   	int3
  5019f4:	cc                   	int3
  5019f5:	cc                   	int3
  5019f6:	cc                   	int3
  5019f7:	cc                   	int3
  5019f8:	cc                   	int3
  5019f9:	cc                   	int3
  5019fa:	cc                   	int3
  5019fb:	cc                   	int3
  5019fc:	cc                   	int3
  5019fd:	cc                   	int3
  5019fe:	cc                   	int3
  5019ff:	cc                   	int3
  501a00:	c3                   	ret
  501a01:	cc                   	int3
  501a02:	cc                   	int3
  501a03:	cc                   	int3
  501a04:	cc                   	int3
  501a05:	cc                   	int3
  501a06:	cc                   	int3
  501a07:	cc                   	int3
  501a08:	cc                   	int3
  501a09:	cc                   	int3
  501a0a:	cc                   	int3
  501a0b:	cc                   	int3
  501a0c:	cc                   	int3
  501a0d:	cc                   	int3
  501a0e:	cc                   	int3
  501a0f:	cc                   	int3
  501a10:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501a14:	8b 08                	mov    ecx,DWORD PTR [eax]
  501a16:	81 f9 00 52 13 00    	cmp    ecx,0x135200
  501a1c:	56                   	push   esi
  501a1d:	75 46                	jne    0x501a65
  501a1f:	8d 70 08             	lea    esi,[eax+0x8]
  501a22:	83 7e 10 03          	cmp    DWORD PTR [esi+0x10],0x3
  501a26:	75 36                	jne    0x501a5e
  501a28:	8b ce                	mov    ecx,esi
  501a2a:	e8 51 c7 1b 00       	call   0x6be180
  501a2f:	8b ce                	mov    ecx,esi
  501a31:	e8 7a c7 1b 00       	call   0x6be1b0
  501a36:	8b 0d 74 c1 91 00    	mov    ecx,DWORD PTR ds:0x91c174
  501a3c:	8d 46 04             	lea    eax,[esi+0x4]
  501a3f:	89 01                	mov    DWORD PTR [ecx],eax
  501a41:	a3 74 c1 91 00       	mov    ds:0x91c174,eax
  501a46:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  501a49:	c7 00 70 c1 91 00    	mov    DWORD PTR [eax],0x91c170
  501a4f:	81 7e 0c 64 0d 42 2c 	cmp    DWORD PTR [esi+0xc],0x2c420d64
  501a56:	75 06                	jne    0x501a5e
  501a58:	89 35 e8 23 8f 00    	mov    DWORD PTR ds:0x8f23e8,esi
  501a5e:	b8 01 00 00 00       	mov    eax,0x1
  501a63:	5e                   	pop    esi
  501a64:	c3                   	ret
  501a65:	81 f9 00 51 13 80    	cmp    ecx,0x80135100
  501a6b:	53                   	push   ebx
  501a6c:	55                   	push   ebp
  501a6d:	57                   	push   edi
  501a6e:	0f 85 b8 00 00 00    	jne    0x501b2c
  501a74:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  501a77:	8d 68 08             	lea    ebp,[eax+0x8]
  501a7a:	8d 5c 01 08          	lea    ebx,[ecx+eax*1+0x8]
  501a7e:	33 f6                	xor    esi,esi
  501a80:	3b eb                	cmp    ebp,ebx
  501a82:	0f 84 9a 00 00 00    	je     0x501b22
  501a88:	eb 06                	jmp    0x501a90
  501a8a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  501a90:	8b 45 00             	mov    eax,DWORD PTR [ebp+0x0]
  501a93:	2d 01 51 13 00       	sub    eax,0x135101
  501a98:	74 2f                	je     0x501ac9
  501a9a:	48                   	dec    eax
  501a9b:	75 4f                	jne    0x501aec
  501a9d:	85 f6                	test   esi,esi
  501a9f:	74 4b                	je     0x501aec
  501aa1:	0f b7 56 50          	movzx  edx,WORD PTR [esi+0x50]
  501aa5:	8d 45 17             	lea    eax,[ebp+0x17]
  501aa8:	83 e0 f0             	and    eax,0xfffffff0
  501aab:	85 d2                	test   edx,edx
  501aad:	74 3d                	je     0x501aec
  501aaf:	8d 4e 58             	lea    ecx,[esi+0x58]
  501ab2:	8b fa                	mov    edi,edx
  501ab4:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  501ab7:	89 02                	mov    DWORD PTR [edx],eax
  501ab9:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  501abc:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  501abf:	89 08                	mov    DWORD PTR [eax],ecx
  501ac1:	83 c0 30             	add    eax,0x30
  501ac4:	4f                   	dec    edi
  501ac5:	75 ed                	jne    0x501ab4
  501ac7:	eb 23                	jmp    0x501aec
  501ac9:	8d 75 17             	lea    esi,[ebp+0x17]
  501acc:	83 e6 f0             	and    esi,0xfffffff0
  501acf:	8a 46 52             	mov    al,BYTE PTR [esi+0x52]
  501ad2:	84 c0                	test   al,al
  501ad4:	75 04                	jne    0x501ada
  501ad6:	c6 46 52 01          	mov    BYTE PTR [esi+0x52],0x1
  501ada:	83 7e 08 03          	cmp    DWORD PTR [esi+0x8],0x3
  501ade:	74 04                	je     0x501ae4
  501ae0:	33 f6                	xor    esi,esi
  501ae2:	eb 08                	jmp    0x501aec
  501ae4:	8d 46 58             	lea    eax,[esi+0x58]
  501ae7:	89 00                	mov    DWORD PTR [eax],eax
  501ae9:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  501aec:	8b 55 04             	mov    edx,DWORD PTR [ebp+0x4]
  501aef:	8d 6c 2a 08          	lea    ebp,[edx+ebp*1+0x8]
  501af3:	3b eb                	cmp    ebp,ebx
  501af5:	75 99                	jne    0x501a90
  501af7:	85 f6                	test   esi,esi
  501af9:	74 27                	je     0x501b22
  501afb:	a1 80 75 91 00       	mov    eax,ds:0x917580
  501b00:	89 30                	mov    DWORD PTR [eax],esi
  501b02:	89 35 80 75 91 00    	mov    DWORD PTR ds:0x917580,esi
  501b08:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  501b0b:	8b 46 54             	mov    eax,DWORD PTR [esi+0x54]
  501b0e:	50                   	push   eax
  501b0f:	b9 50 3b 9a 00       	mov    ecx,0x9a3b50
  501b14:	c7 06 7c 75 91 00    	mov    DWORD PTR [esi],0x91757c
  501b1a:	e8 c1 7e 22 00       	call   0x7299e0
  501b1f:	89 70 08             	mov    DWORD PTR [eax+0x8],esi
  501b22:	5f                   	pop    edi
  501b23:	5d                   	pop    ebp
  501b24:	5b                   	pop    ebx
  501b25:	b8 01 00 00 00       	mov    eax,0x1
  501b2a:	5e                   	pop    esi
  501b2b:	c3                   	ret
  501b2c:	81 f9 00 50 13 80    	cmp    ecx,0x80135000
  501b32:	0f 85 a8 00 00 00    	jne    0x501be0
  501b38:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  501b3b:	8d 78 08             	lea    edi,[eax+0x8]
  501b3e:	8d 6c 01 08          	lea    ebp,[ecx+eax*1+0x8]
  501b42:	33 f6                	xor    esi,esi
  501b44:	32 db                	xor    bl,bl
  501b46:	3b fd                	cmp    edi,ebp
  501b48:	0f 84 88 00 00 00    	je     0x501bd6
  501b4e:	8b ff                	mov    edi,edi
  501b50:	8b 07                	mov    eax,DWORD PTR [edi]
  501b52:	2d 01 50 13 00       	sub    eax,0x135001
  501b57:	74 2a                	je     0x501b83
  501b59:	48                   	dec    eax
  501b5a:	74 0e                	je     0x501b6a
  501b5c:	48                   	dec    eax
  501b5d:	75 41                	jne    0x501ba0
  501b5f:	8d 57 17             	lea    edx,[edi+0x17]
  501b62:	83 e2 f0             	and    edx,0xfffffff0
  501b65:	89 56 18             	mov    DWORD PTR [esi+0x18],edx
  501b68:	eb 36                	jmp    0x501ba0
  501b6a:	8d 4f 17             	lea    ecx,[edi+0x17]
  501b6d:	83 e1 f0             	and    ecx,0xfffffff0
  501b70:	84 db                	test   bl,bl
  501b72:	8d 41 10             	lea    eax,[ecx+0x10]
  501b75:	89 4e 10             	mov    DWORD PTR [esi+0x10],ecx
  501b78:	89 01                	mov    DWORD PTR [ecx],eax
  501b7a:	74 24                	je     0x501ba0
  501b7c:	e8 af f4 14 00       	call   0x651030
  501b81:	eb 1d                	jmp    0x501ba0
  501b83:	8d 77 17             	lea    esi,[edi+0x17]
  501b86:	83 e6 f0             	and    esi,0xfffffff0
  501b89:	8a 46 0a             	mov    al,BYTE PTR [esi+0xa]
  501b8c:	84 c0                	test   al,al
  501b8e:	0f 94 c3             	sete   bl
  501b91:	84 c0                	test   al,al
  501b93:	75 04                	jne    0x501b99
  501b95:	c6 46 0a 01          	mov    BYTE PTR [esi+0xa],0x1
  501b99:	66 83 7e 08 04       	cmp    WORD PTR [esi+0x8],0x4
  501b9e:	75 82                	jne    0x501b22
  501ba0:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  501ba3:	8d 7c 0f 08          	lea    edi,[edi+ecx*1+0x8]
  501ba7:	3b fd                	cmp    edi,ebp
  501ba9:	75 a5                	jne    0x501b50
  501bab:	85 f6                	test   esi,esi
  501bad:	74 27                	je     0x501bd6
  501baf:	a1 78 75 91 00       	mov    eax,ds:0x917578
  501bb4:	89 30                	mov    DWORD PTR [eax],esi
  501bb6:	89 35 78 75 91 00    	mov    DWORD PTR ds:0x917578,esi
  501bbc:	8b 56 0c             	mov    edx,DWORD PTR [esi+0xc]
  501bbf:	52                   	push   edx
  501bc0:	b9 50 3b 9a 00       	mov    ecx,0x9a3b50
  501bc5:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  501bc8:	c7 06 74 75 91 00    	mov    DWORD PTR [esi],0x917574
  501bce:	e8 0d 7e 22 00       	call   0x7299e0
  501bd3:	89 70 0c             	mov    DWORD PTR [eax+0xc],esi
  501bd6:	5f                   	pop    edi
  501bd7:	5d                   	pop    ebp
  501bd8:	5b                   	pop    ebx
  501bd9:	b8 01 00 00 00       	mov    eax,0x1
  501bde:	5e                   	pop    esi
  501bdf:	c3                   	ret
  501be0:	5f                   	pop    edi
  501be1:	5d                   	pop    ebp
  501be2:	5b                   	pop    ebx
  501be3:	33 c0                	xor    eax,eax
  501be5:	5e                   	pop    esi
  501be6:	c3                   	ret
  501be7:	cc                   	int3
  501be8:	cc                   	int3
  501be9:	cc                   	int3
  501bea:	cc                   	int3
  501beb:	cc                   	int3
  501bec:	cc                   	int3
  501bed:	cc                   	int3
  501bee:	cc                   	int3
  501bef:	cc                   	int3
  501bf0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501bf4:	8b 08                	mov    ecx,DWORD PTR [eax]
  501bf6:	81 f9 00 52 13 00    	cmp    ecx,0x135200
  501bfc:	75 32                	jne    0x501c30
  501bfe:	83 78 18 03          	cmp    DWORD PTR [eax+0x18],0x3
  501c02:	0f 85 e5 00 00 00    	jne    0x501ced
  501c08:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  501c0b:	8b 50 10             	mov    edx,DWORD PTR [eax+0x10]
  501c0e:	89 0a                	mov    DWORD PTR [edx],ecx
  501c10:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  501c13:	81 78 14 64 0d 42 2c 	cmp    DWORD PTR [eax+0x14],0x2c420d64
  501c1a:	0f 85 cd 00 00 00    	jne    0x501ced
  501c20:	c7 05 e8 23 8f 00 08 	mov    DWORD PTR ds:0x8f23e8,0x917408
  501c27:	74 91 00 
  501c2a:	b8 01 00 00 00       	mov    eax,0x1
  501c2f:	c3                   	ret
  501c30:	81 f9 00 51 13 80    	cmp    ecx,0x80135100
  501c36:	75 5d                	jne    0x501c95
  501c38:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  501c3b:	8d 48 08             	lea    ecx,[eax+0x8]
  501c3e:	8d 44 02 08          	lea    eax,[edx+eax*1+0x8]
  501c42:	3b c8                	cmp    ecx,eax
  501c44:	0f 84 a3 00 00 00    	je     0x501ced
  501c4a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  501c50:	81 39 01 51 13 00    	cmp    DWORD PTR [ecx],0x135101
  501c56:	74 11                	je     0x501c69
  501c58:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  501c5b:	8d 4c 11 08          	lea    ecx,[ecx+edx*1+0x8]
  501c5f:	3b c8                	cmp    ecx,eax
  501c61:	75 ed                	jne    0x501c50
  501c63:	b8 01 00 00 00       	mov    eax,0x1
  501c68:	c3                   	ret
  501c69:	8d 41 17             	lea    eax,[ecx+0x17]
  501c6c:	83 e0 f0             	and    eax,0xfffffff0
  501c6f:	83 78 08 03          	cmp    DWORD PTR [eax+0x8],0x3
  501c73:	75 78                	jne    0x501ced
  501c75:	8b 08                	mov    ecx,DWORD PTR [eax]
  501c77:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  501c7a:	89 0a                	mov    DWORD PTR [edx],ecx
  501c7c:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  501c7f:	8b 48 54             	mov    ecx,DWORD PTR [eax+0x54]
  501c82:	8b 14 8d b0 3b 9a 00 	mov    edx,DWORD PTR [ecx*4+0x9a3bb0]
  501c89:	c7 42 08 00 00 00 00 	mov    DWORD PTR [edx+0x8],0x0
  501c90:	8b 40 54             	mov    eax,DWORD PTR [eax+0x54]
  501c93:	eb 4d                	jmp    0x501ce2
  501c95:	81 f9 00 50 13 80    	cmp    ecx,0x80135000
  501c9b:	75 56                	jne    0x501cf3
  501c9d:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  501ca0:	8d 48 08             	lea    ecx,[eax+0x8]
  501ca3:	8d 44 02 08          	lea    eax,[edx+eax*1+0x8]
  501ca7:	3b c8                	cmp    ecx,eax
  501ca9:	74 42                	je     0x501ced
  501cab:	8b 01                	mov    eax,DWORD PTR [ecx]
  501cad:	8d 49 00             	lea    ecx,[ecx+0x0]
  501cb0:	3d 01 50 13 00       	cmp    eax,0x135001
  501cb5:	75 f9                	jne    0x501cb0
  501cb7:	8d 41 17             	lea    eax,[ecx+0x17]
  501cba:	83 e0 f0             	and    eax,0xfffffff0
  501cbd:	66 83 78 08 04       	cmp    WORD PTR [eax+0x8],0x4
  501cc2:	75 29                	jne    0x501ced
  501cc4:	8b 08                	mov    ecx,DWORD PTR [eax]
  501cc6:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  501cc9:	89 0a                	mov    DWORD PTR [edx],ecx
  501ccb:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  501cce:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  501cd1:	8b 14 8d b0 3b 9a 00 	mov    edx,DWORD PTR [ecx*4+0x9a3bb0]
  501cd8:	c7 42 0c 00 00 00 00 	mov    DWORD PTR [edx+0xc],0x0
  501cdf:	8b 40 0c             	mov    eax,DWORD PTR [eax+0xc]
  501ce2:	50                   	push   eax
  501ce3:	b9 50 3b 9a 00       	mov    ecx,0x9a3b50
  501ce8:	e8 43 7d 22 00       	call   0x729a30
  501ced:	b8 01 00 00 00       	mov    eax,0x1
  501cf2:	c3                   	ret
  501cf3:	33 c0                	xor    eax,eax
  501cf5:	c3                   	ret
  501cf6:	cc                   	int3
  501cf7:	cc                   	int3
  501cf8:	cc                   	int3
  501cf9:	cc                   	int3
  501cfa:	cc                   	int3
  501cfb:	cc                   	int3
  501cfc:	cc                   	int3
  501cfd:	cc                   	int3
  501cfe:	cc                   	int3
  501cff:	cc                   	int3
  501d00:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  501d04:	85 c0                	test   eax,eax
  501d06:	75 01                	jne    0x501d09
  501d08:	c3                   	ret
  501d09:	8b 0d f0 c0 91 00    	mov    ecx,DWORD PTR ds:0x91c0f0
  501d0f:	89 01                	mov    DWORD PTR [ecx],eax
  501d11:	a3 f0 c0 91 00       	mov    ds:0x91c0f0,eax
  501d16:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  501d19:	c7 00 ec c0 91 00    	mov    DWORD PTR [eax],0x91c0ec
  501d1f:	b8 01 00 00 00       	mov    eax,0x1
  501d24:	c3                   	ret
  501d25:	cc                   	int3
  501d26:	cc                   	int3
  501d27:	cc                   	int3
  501d28:	cc                   	int3
  501d29:	cc                   	int3
  501d2a:	cc                   	int3
  501d2b:	cc                   	int3
  501d2c:	cc                   	int3
  501d2d:	cc                   	int3
  501d2e:	cc                   	int3
  501d2f:	cc                   	int3
  501d30:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  501d34:	85 c9                	test   ecx,ecx
  501d36:	75 03                	jne    0x501d3b
  501d38:	33 c0                	xor    eax,eax
  501d3a:	c3                   	ret
  501d3b:	8b 01                	mov    eax,DWORD PTR [ecx]
  501d3d:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  501d40:	89 01                	mov    DWORD PTR [ecx],eax
  501d42:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  501d45:	b8 01 00 00 00       	mov    eax,0x1
  501d4a:	c3                   	ret
  501d4b:	cc                   	int3
  501d4c:	cc                   	int3
  501d4d:	cc                   	int3
  501d4e:	cc                   	int3
  501d4f:	cc                   	int3
  501d50:	55                   	push   ebp
  501d51:	8b ec                	mov    ebp,esp
  501d53:	83 e4 f0             	and    esp,0xfffffff0
  501d56:	81 ec e4 00 00 00    	sub    esp,0xe4
  501d5c:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  501d5f:	33 c9                	xor    ecx,ecx
  501d61:	53                   	push   ebx
  501d62:	56                   	push   esi
  501d63:	57                   	push   edi
  501d64:	8b 7d 08             	mov    edi,DWORD PTR [ebp+0x8]
  501d67:	89 0f                	mov    DWORD PTR [edi],ecx
  501d69:	89 4f 60             	mov    DWORD PTR [edi+0x60],ecx
  501d6c:	89 8f c0 00 00 00    	mov    DWORD PTR [edi+0xc0],ecx
  501d72:	89 8f c4 00 00 00    	mov    DWORD PTR [edi+0xc4],ecx
  501d78:	89 8f c8 00 00 00    	mov    DWORD PTR [edi+0xc8],ecx
  501d7e:	89 8f cc 00 00 00    	mov    DWORD PTR [edi+0xcc],ecx
  501d84:	8b 10                	mov    edx,DWORD PTR [eax]
  501d86:	8b 1d 74 75 91 00    	mov    ebx,DWORD PTR ds:0x917574
  501d8c:	81 fb 74 75 91 00    	cmp    ebx,0x917574
  501d92:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  501d96:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  501d99:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  501d9c:	89 54 24 14          	mov    DWORD PTR [esp+0x14],edx
  501da0:	8d 54 24 20          	lea    edx,[esp+0x20]
  501da4:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  501da8:	89 94 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],edx
  501daf:	8d 44 24 30          	lea    eax,[esp+0x30]
  501db3:	8d 94 24 d0 00 00 00 	lea    edx,[esp+0xd0]
  501dba:	89 84 24 d4 00 00 00 	mov    DWORD PTR [esp+0xd4],eax
  501dc1:	89 94 24 d8 00 00 00 	mov    DWORD PTR [esp+0xd8],edx
  501dc8:	89 8c 24 dc 00 00 00 	mov    DWORD PTR [esp+0xdc],ecx
  501dcf:	c7 84 24 e0 00 00 00 	mov    DWORD PTR [esp+0xe0],0x7f7fffff
  501dd6:	ff ff 7f 7f 
  501dda:	89 8c 24 e4 00 00 00 	mov    DWORD PTR [esp+0xe4],ecx
  501de1:	89 8c 24 e8 00 00 00 	mov    DWORD PTR [esp+0xe8],ecx
  501de8:	89 4c 24 20          	mov    DWORD PTR [esp+0x20],ecx
  501dec:	89 4c 24 24          	mov    DWORD PTR [esp+0x24],ecx
  501df0:	89 4c 24 28          	mov    DWORD PTR [esp+0x28],ecx
  501df4:	c7 44 24 2c 00 00 80 	mov    DWORD PTR [esp+0x2c],0x3f800000
  501dfb:	3f 
  501dfc:	89 5c 24 0c          	mov    DWORD PTR [esp+0xc],ebx
  501e00:	0f 84 b8 00 00 00    	je     0x501ebe
  501e06:	eb 08                	jmp    0x501e10
  501e08:	8b 5c 24 0c          	mov    ebx,DWORD PTR [esp+0xc]
  501e0c:	8d 64 24 00          	lea    esp,[esp+0x0]
  501e10:	83 bc 24 e8 00 00 00 	cmp    DWORD PTR [esp+0xe8],0xa
  501e17:	0a 
  501e18:	0f 8d a0 00 00 00    	jge    0x501ebe
  501e1e:	8b 84 24 d8 00 00 00 	mov    eax,DWORD PTR [esp+0xd8]
  501e25:	39 84 24 d4 00 00 00 	cmp    DWORD PTR [esp+0xd4],eax
  501e2c:	0f 83 8c 00 00 00    	jae    0x501ebe
  501e32:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  501e36:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  501e3a:	8b 4b 10             	mov    ecx,DWORD PTR [ebx+0x10]
  501e3d:	52                   	push   edx
  501e3e:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  501e42:	50                   	push   eax
  501e43:	52                   	push   edx
  501e44:	e8 a7 f2 14 00       	call   0x6510f0
  501e49:	85 c0                	test   eax,eax
  501e4b:	74 5f                	je     0x501eac
  501e4d:	0f bf 78 0e          	movsx  edi,WORD PTR [eax+0xe]
  501e51:	8b 4b 18             	mov    ecx,DWORD PTR [ebx+0x18]
  501e54:	f7 df                	neg    edi
  501e56:	33 f6                	xor    esi,esi
  501e58:	85 ff                	test   edi,edi
  501e5a:	89 4c 24 1c          	mov    DWORD PTR [esp+0x1c],ecx
  501e5e:	7e 49                	jle    0x501ea9
  501e60:	8d 58 1c             	lea    ebx,[eax+0x1c]
  501e63:	83 bc 24 e8 00 00 00 	cmp    DWORD PTR [esp+0xe8],0xa
  501e6a:	0a 
  501e6b:	7d 38                	jge    0x501ea5
  501e6d:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  501e71:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  501e75:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  501e79:	52                   	push   edx
  501e7a:	50                   	push   eax
  501e7b:	0f bf 03             	movsx  eax,WORD PTR [ebx]
  501e7e:	51                   	push   ecx
  501e7f:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  501e83:	8d 14 40             	lea    edx,[eax+eax*2]
  501e86:	c1 e2 05             	shl    edx,0x5
  501e89:	03 d1                	add    edx,ecx
  501e8b:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  501e8e:	52                   	push   edx
  501e8f:	8d 44 24 30          	lea    eax,[esp+0x30]
  501e93:	50                   	push   eax
  501e94:	51                   	push   ecx
  501e95:	e8 86 a1 ff ff       	call   0x4fc020
  501e9a:	83 c4 18             	add    esp,0x18
  501e9d:	46                   	inc    esi
  501e9e:	83 c3 02             	add    ebx,0x2
  501ea1:	3b f7                	cmp    esi,edi
  501ea3:	7c be                	jl     0x501e63
  501ea5:	8b 5c 24 0c          	mov    ebx,DWORD PTR [esp+0xc]
  501ea9:	8b 7d 08             	mov    edi,DWORD PTR [ebp+0x8]
  501eac:	8b 1b                	mov    ebx,DWORD PTR [ebx]
  501eae:	81 fb 74 75 91 00    	cmp    ebx,0x917574
  501eb4:	89 5c 24 0c          	mov    DWORD PTR [esp+0xc],ebx
  501eb8:	0f 85 4a ff ff ff    	jne    0x501e08
  501ebe:	a1 ec c0 91 00       	mov    eax,ds:0x91c0ec
  501ec3:	3d ec c0 91 00       	cmp    eax,0x91c0ec
  501ec8:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  501ecc:	74 5b                	je     0x501f29
  501ece:	8b ff                	mov    edi,edi
  501ed0:	8b 5c 24 0c          	mov    ebx,DWORD PTR [esp+0xc]
  501ed4:	8b 43 28             	mov    eax,DWORD PTR [ebx+0x28]
  501ed7:	85 c0                	test   eax,eax
  501ed9:	74 3d                	je     0x501f18
  501edb:	8b 73 2c             	mov    esi,DWORD PTR [ebx+0x2c]
  501ede:	83 c3 2c             	add    ebx,0x2c
  501ee1:	85 f6                	test   esi,esi
  501ee3:	74 33                	je     0x501f18
  501ee5:	3b f3                	cmp    esi,ebx
  501ee7:	74 2f                	je     0x501f18
  501ee9:	85 f6                	test   esi,esi
  501eeb:	74 05                	je     0x501ef2
  501eed:	8d 46 08             	lea    eax,[esi+0x8]
  501ef0:	eb 02                	jmp    0x501ef4
  501ef2:	33 c0                	xor    eax,eax
  501ef4:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  501ef8:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  501efc:	52                   	push   edx
  501efd:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  501f01:	51                   	push   ecx
  501f02:	52                   	push   edx
  501f03:	50                   	push   eax
  501f04:	8d 44 24 30          	lea    eax,[esp+0x30]
  501f08:	50                   	push   eax
  501f09:	57                   	push   edi
  501f0a:	e8 11 a1 ff ff       	call   0x4fc020
  501f0f:	8b 36                	mov    esi,DWORD PTR [esi]
  501f11:	83 c4 18             	add    esp,0x18
  501f14:	85 f6                	test   esi,esi
  501f16:	75 cd                	jne    0x501ee5
  501f18:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  501f1c:	8b 01                	mov    eax,DWORD PTR [ecx]
  501f1e:	3d ec c0 91 00       	cmp    eax,0x91c0ec
  501f23:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  501f27:	75 a7                	jne    0x501ed0
  501f29:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  501f2f:	8b 94 24 dc 00 00 00 	mov    edx,DWORD PTR [esp+0xdc]
  501f36:	d8 a4 24 dc 00 00 00 	fsub   DWORD PTR [esp+0xdc]
  501f3d:	89 54 24 0c          	mov    DWORD PTR [esp+0xc],edx
  501f41:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  501f45:	d9 84 24 dc 00 00 00 	fld    DWORD PTR [esp+0xdc]
  501f4c:	d8 1d 6c 09 89 00    	fcomp  DWORD PTR ds:0x89096c
  501f52:	df e0                	fnstsw ax
  501f54:	f6 c4 41             	test   ah,0x41
  501f57:	75 19                	jne    0x501f72
  501f59:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  501f5f:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  501f66:	00 
  501f67:	d8 b4 24 dc 00 00 00 	fdiv   DWORD PTR [esp+0xdc]
  501f6e:	d9 5c 24 0c          	fstp   DWORD PTR [esp+0xc]
  501f72:	8b 84 24 d0 00 00 00 	mov    eax,DWORD PTR [esp+0xd0]
  501f79:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  501f7d:	d8 08                	fmul   DWORD PTR [eax]
  501f7f:	8b 8c 24 d4 00 00 00 	mov    ecx,DWORD PTR [esp+0xd4]
  501f86:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  501f8a:	d8 48 04             	fmul   DWORD PTR [eax+0x4]
  501f8d:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  501f91:	d8 48 08             	fmul   DWORD PTR [eax+0x8]
  501f94:	d9 54 24 18          	fst    DWORD PTR [esp+0x18]
  501f98:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  501f9c:	d8 48 0c             	fmul   DWORD PTR [eax+0xc]
  501f9f:	8d 44 24 30          	lea    eax,[esp+0x30]
  501fa3:	3b c1                	cmp    eax,ecx
  501fa5:	d9 54 24 14          	fst    DWORD PTR [esp+0x14]
  501fa9:	73 49                	jae    0x501ff4
  501fab:	8d 54 24 30          	lea    edx,[esp+0x30]
  501faf:	2b ca                	sub    ecx,edx
  501fb1:	49                   	dec    ecx
  501fb2:	c1 e9 04             	shr    ecx,0x4
  501fb5:	8d 44 24 38          	lea    eax,[esp+0x38]
  501fb9:	41                   	inc    ecx
  501fba:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  501fc0:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  501fc4:	83 c0 10             	add    eax,0x10
  501fc7:	49                   	dec    ecx
  501fc8:	d8 48 e8             	fmul   DWORD PTR [eax-0x18]
  501fcb:	de c4                	faddp  st(4),st
  501fcd:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  501fd1:	d8 48 ec             	fmul   DWORD PTR [eax-0x14]
  501fd4:	de c3                	faddp  st(3),st
  501fd6:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  501fda:	d8 48 f0             	fmul   DWORD PTR [eax-0x10]
  501fdd:	de c2                	faddp  st(2),st
  501fdf:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  501fe3:	d8 48 f4             	fmul   DWORD PTR [eax-0xc]
  501fe6:	de c1                	faddp  st(1),st
  501fe8:	75 d6                	jne    0x501fc0
  501fea:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  501fee:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  501ff2:	eb 04                	jmp    0x501ff8
  501ff4:	dd d8                	fstp   st(0)
  501ff6:	dd d8                	fstp   st(0)
  501ff8:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  501ffc:	d9 c9                	fxch   st(1)
  501ffe:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  502002:	d9 9f c0 00 00 00    	fstp   DWORD PTR [edi+0xc0]
  502008:	89 87 c8 00 00 00    	mov    DWORD PTR [edi+0xc8],eax
  50200e:	8b 84 24 e8 00 00 00 	mov    eax,DWORD PTR [esp+0xe8]
  502015:	d9 9f c4 00 00 00    	fstp   DWORD PTR [edi+0xc4]
  50201b:	89 8f cc 00 00 00    	mov    DWORD PTR [edi+0xcc],ecx
  502021:	5f                   	pop    edi
  502022:	5e                   	pop    esi
  502023:	5b                   	pop    ebx
  502024:	8b e5                	mov    esp,ebp
  502026:	5d                   	pop    ebp
  502027:	c3                   	ret
  502028:	cc                   	int3
  502029:	cc                   	int3
  50202a:	cc                   	int3
  50202b:	cc                   	int3
  50202c:	cc                   	int3
  50202d:	cc                   	int3
  50202e:	cc                   	int3
  50202f:	cc                   	int3
  502030:	55                   	push   ebp
  502031:	8b ec                	mov    ebp,esp
  502033:	83 e4 f0             	and    esp,0xfffffff0
  502036:	83 ec 78             	sub    esp,0x78
  502039:	56                   	push   esi
  50203a:	8b 75 0c             	mov    esi,DWORD PTR [ebp+0xc]
  50203d:	57                   	push   edi
  50203e:	8b 7d 08             	mov    edi,DWORD PTR [ebp+0x8]
  502041:	56                   	push   esi
  502042:	8b cf                	mov    ecx,edi
  502044:	e8 27 a4 ff ff       	call   0x4fc470
  502049:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  50204c:	50                   	push   eax
  50204d:	8d 4c 24 44          	lea    ecx,[esp+0x44]
  502051:	51                   	push   ecx
  502052:	e8 e9 c0 1b 00       	call   0x6be140
  502057:	8b 56 50             	mov    edx,DWORD PTR [esi+0x50]
  50205a:	8b 46 60             	mov    eax,DWORD PTR [esi+0x60]
  50205d:	8b 4e 70             	mov    ecx,DWORD PTR [esi+0x70]
  502060:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  502064:	8b 56 54             	mov    edx,DWORD PTR [esi+0x54]
  502067:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  50206b:	8b 46 64             	mov    eax,DWORD PTR [esi+0x64]
  50206e:	89 4c 24 20          	mov    DWORD PTR [esp+0x20],ecx
  502072:	8b 4e 74             	mov    ecx,DWORD PTR [esi+0x74]
  502075:	89 54 24 28          	mov    DWORD PTR [esp+0x28],edx
  502079:	8b 56 58             	mov    edx,DWORD PTR [esi+0x58]
  50207c:	89 44 24 2c          	mov    DWORD PTR [esp+0x2c],eax
  502080:	8b 46 68             	mov    eax,DWORD PTR [esi+0x68]
  502083:	89 4c 24 30          	mov    DWORD PTR [esp+0x30],ecx
  502087:	8b 4e 78             	mov    ecx,DWORD PTR [esi+0x78]
  50208a:	89 54 24 38          	mov    DWORD PTR [esp+0x38],edx
  50208e:	8d 54 24 18          	lea    edx,[esp+0x18]
  502092:	89 44 24 3c          	mov    DWORD PTR [esp+0x3c],eax
  502096:	52                   	push   edx
  502097:	8d 44 24 4c          	lea    eax,[esp+0x4c]
  50209b:	89 4c 24 44          	mov    DWORD PTR [esp+0x44],ecx
  50209f:	50                   	push   eax
  5020a0:	8b ca                	mov    ecx,edx
  5020a2:	51                   	push   ecx
  5020a3:	c7 44 24 30 00 00 00 	mov    DWORD PTR [esp+0x30],0x0
  5020aa:	00 
  5020ab:	c7 44 24 40 00 00 00 	mov    DWORD PTR [esp+0x40],0x0
  5020b2:	00 
  5020b3:	c7 44 24 50 00 00 00 	mov    DWORD PTR [esp+0x50],0x0
  5020ba:	00 
  5020bb:	e8 60 b8 1b 00       	call   0x6bd920
  5020c0:	8d 54 24 34          	lea    edx,[esp+0x34]
  5020c4:	52                   	push   edx
  5020c5:	8d 44 24 58          	lea    eax,[esp+0x58]
  5020c9:	50                   	push   eax
  5020ca:	8b ca                	mov    ecx,edx
  5020cc:	51                   	push   ecx
  5020cd:	e8 4e b8 1b 00       	call   0x6bd920
  5020d2:	8d 54 24 50          	lea    edx,[esp+0x50]
  5020d6:	52                   	push   edx
  5020d7:	8d 44 24 64          	lea    eax,[esp+0x64]
  5020db:	50                   	push   eax
  5020dc:	8b ca                	mov    ecx,edx
  5020de:	51                   	push   ecx
  5020df:	e8 3c b8 1b 00       	call   0x6bd920
  5020e4:	8b 54 24 3c          	mov    edx,DWORD PTR [esp+0x3c]
  5020e8:	8b 44 24 40          	mov    eax,DWORD PTR [esp+0x40]
  5020ec:	8b 4c 24 44          	mov    ecx,DWORD PTR [esp+0x44]
  5020f0:	89 57 50             	mov    DWORD PTR [edi+0x50],edx
  5020f3:	8b 54 24 4c          	mov    edx,DWORD PTR [esp+0x4c]
  5020f7:	89 47 60             	mov    DWORD PTR [edi+0x60],eax
  5020fa:	8b 44 24 50          	mov    eax,DWORD PTR [esp+0x50]
  5020fe:	89 4f 70             	mov    DWORD PTR [edi+0x70],ecx
  502101:	8b 4c 24 54          	mov    ecx,DWORD PTR [esp+0x54]
  502105:	89 57 54             	mov    DWORD PTR [edi+0x54],edx
  502108:	8b 54 24 5c          	mov    edx,DWORD PTR [esp+0x5c]
  50210c:	89 47 64             	mov    DWORD PTR [edi+0x64],eax
  50210f:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  502113:	89 4f 74             	mov    DWORD PTR [edi+0x74],ecx
  502116:	8b 4c 24 64          	mov    ecx,DWORD PTR [esp+0x64]
  50211a:	83 c4 2c             	add    esp,0x2c
  50211d:	89 57 58             	mov    DWORD PTR [edi+0x58],edx
  502120:	89 47 68             	mov    DWORD PTR [edi+0x68],eax
  502123:	89 4f 78             	mov    DWORD PTR [edi+0x78],ecx
  502126:	5f                   	pop    edi
  502127:	5e                   	pop    esi
  502128:	8b e5                	mov    esp,ebp
  50212a:	5d                   	pop    ebp
  50212b:	c3                   	ret
  50212c:	cc                   	int3
  50212d:	cc                   	int3
  50212e:	cc                   	int3
  50212f:	cc                   	int3
  502130:	55                   	push   ebp
  502131:	8b ec                	mov    ebp,esp
  502133:	83 e4 f0             	and    esp,0xfffffff0
  502136:	81 ec 34 04 00 00    	sub    esp,0x434
  50213c:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  50213f:	85 c0                	test   eax,eax
  502141:	53                   	push   ebx
  502142:	56                   	push   esi
  502143:	57                   	push   edi
  502144:	75 0a                	jne    0x502150
  502146:	83 c8 ff             	or     eax,0xffffffff
  502149:	5f                   	pop    edi
  50214a:	5e                   	pop    esi
  50214b:	5b                   	pop    ebx
  50214c:	8b e5                	mov    esp,ebp
  50214e:	5d                   	pop    ebp
  50214f:	c3                   	ret
  502150:	8b 4d 1c             	mov    ecx,DWORD PTR [ebp+0x1c]
  502153:	85 c9                	test   ecx,ecx
  502155:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  502158:	74 09                	je     0x502163
  50215a:	8b 49 40             	mov    ecx,DWORD PTR [ecx+0x40]
  50215d:	85 c9                	test   ecx,ecx
  50215f:	74 02                	je     0x502163
  502161:	8b c1                	mov    eax,ecx
  502163:	50                   	push   eax
  502164:	8d 84 24 c4 03 00 00 	lea    eax,[esp+0x3c4]
  50216b:	50                   	push   eax
  50216c:	e8 cf bf 1b 00       	call   0x6be140
  502171:	8b 5d 0c             	mov    ebx,DWORD PTR [ebp+0xc]
  502174:	83 c4 08             	add    esp,0x8
  502177:	8d 73 24             	lea    esi,[ebx+0x24]
  50217a:	33 ff                	xor    edi,edi
  50217c:	8d 64 24 00          	lea    esp,[esp+0x0]
  502180:	8b 46 fc             	mov    eax,DWORD PTR [esi-0x4]
  502183:	83 f8 04             	cmp    eax,0x4
  502186:	0f 87 eb 01 00 00    	ja     0x502377
  50218c:	ff 24 85 0c 25 50 00 	jmp    DWORD PTR [eax*4+0x50250c]
  502193:	d9 05 a8 2f 89 00    	fld    DWORD PTR ds:0x892fa8
  502199:	68 00 00 80 3f       	push   0x3f800000
  50219e:	d8 66 04             	fsub   DWORD PTR [esi+0x4]
  5021a1:	83 ec 08             	sub    esp,0x8
  5021a4:	8d 8c 3c 6c 01 00 00 	lea    ecx,[esp+edi*1+0x16c]
  5021ab:	d9 5c 24 04          	fstp   DWORD PTR [esp+0x4]
  5021af:	d9 06                	fld    DWORD PTR [esi]
  5021b1:	d8 05 14 5b 89 00    	fadd   DWORD PTR ds:0x895b14
  5021b7:	d9 1c 24             	fstp   DWORD PTR [esp]
  5021ba:	51                   	push   ecx
  5021bb:	e9 af 01 00 00       	jmp    0x50236f
  5021c0:	d9 83 80 00 00 00    	fld    DWORD PTR [ebx+0x80]
  5021c6:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  5021c9:	d8 20                	fsub   DWORD PTR [eax]
  5021cb:	d9 9c 3c 60 01 00 00 	fstp   DWORD PTR [esp+edi*1+0x160]
  5021d2:	d9 83 84 00 00 00    	fld    DWORD PTR [ebx+0x84]
  5021d8:	d8 60 04             	fsub   DWORD PTR [eax+0x4]
  5021db:	d9 9c 3c 64 01 00 00 	fstp   DWORD PTR [esp+edi*1+0x164]
  5021e2:	d9 83 88 00 00 00    	fld    DWORD PTR [ebx+0x88]
  5021e8:	d8 60 08             	fsub   DWORD PTR [eax+0x8]
  5021eb:	d9 9c 3c 68 01 00 00 	fstp   DWORD PTR [esp+edi*1+0x168]
  5021f2:	e9 80 01 00 00       	jmp    0x502377
  5021f7:	d9 05 a8 2f 89 00    	fld    DWORD PTR ds:0x892fa8
  5021fd:	68 00 00 80 3f       	push   0x3f800000
  502202:	d8 66 04             	fsub   DWORD PTR [esi+0x4]
  502205:	83 ec 08             	sub    esp,0x8
  502208:	8d 9c 3c 6c 01 00 00 	lea    ebx,[esp+edi*1+0x16c]
  50220f:	d9 5c 24 04          	fstp   DWORD PTR [esp+0x4]
  502213:	d9 06                	fld    DWORD PTR [esi]
  502215:	d8 05 14 5b 89 00    	fadd   DWORD PTR ds:0x895b14
  50221b:	d9 1c 24             	fstp   DWORD PTR [esp]
  50221e:	53                   	push   ebx
  50221f:	e8 fc a0 ff ff       	call   0x4fc320
  502224:	d9 03                	fld    DWORD PTR [ebx]
  502226:	d9 84 3c 74 01 00 00 	fld    DWORD PTR [esp+edi*1+0x174]
  50222d:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  502231:	d9 e0                	fchs
  502233:	51                   	push   ecx
  502234:	d9 1b                	fstp   DWORD PTR [ebx]
  502236:	8b 13                	mov    edx,DWORD PTR [ebx]
  502238:	d9 84 3c 7c 01 00 00 	fld    DWORD PTR [esp+edi*1+0x17c]
  50223f:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  502243:	d9 e0                	fchs
  502245:	8d 94 24 d4 03 00 00 	lea    edx,[esp+0x3d4]
  50224c:	d9 9c 3c 78 01 00 00 	fstp   DWORD PTR [esp+edi*1+0x178]
  502253:	8b 84 3c 78 01 00 00 	mov    eax,DWORD PTR [esp+edi*1+0x178]
  50225a:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  50225e:	52                   	push   edx
  50225f:	d9 94 3c 80 01 00 00 	fst    DWORD PTR [esp+edi*1+0x180]
  502266:	8b c1                	mov    eax,ecx
  502268:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  50226c:	50                   	push   eax
  50226d:	c7 44 24 38 00 00 00 	mov    DWORD PTR [esp+0x38],0x0
  502274:	00 
  502275:	e8 a6 b6 1b 00       	call   0x6bd920
  50227a:	8b 4c 24 2c          	mov    ecx,DWORD PTR [esp+0x2c]
  50227e:	8b 54 24 30          	mov    edx,DWORD PTR [esp+0x30]
  502282:	8b 44 24 34          	mov    eax,DWORD PTR [esp+0x34]
  502286:	89 0b                	mov    DWORD PTR [ebx],ecx
  502288:	8b 5d 0c             	mov    ebx,DWORD PTR [ebp+0xc]
  50228b:	83 c4 1c             	add    esp,0x1c
  50228e:	89 94 3c 64 01 00 00 	mov    DWORD PTR [esp+edi*1+0x164],edx
  502295:	89 84 3c 68 01 00 00 	mov    DWORD PTR [esp+edi*1+0x168],eax
  50229c:	e9 d6 00 00 00       	jmp    0x502377
  5022a1:	83 f8 02             	cmp    eax,0x2
  5022a4:	8b 0d 2c 39 9b 00    	mov    ecx,DWORD PTR ds:0x9b392c
  5022aa:	75 1c                	jne    0x5022c8
  5022ac:	8b 91 88 01 00 00    	mov    edx,DWORD PTR [ecx+0x188]
  5022b2:	8b 81 84 01 00 00    	mov    eax,DWORD PTR [ecx+0x184]
  5022b8:	8b 89 80 01 00 00    	mov    ecx,DWORD PTR [ecx+0x180]
  5022be:	52                   	push   edx
  5022bf:	50                   	push   eax
  5022c0:	51                   	push   ecx
  5022c1:	8d 54 24 2c          	lea    edx,[esp+0x2c]
  5022c5:	52                   	push   edx
  5022c6:	eb 2b                	jmp    0x5022f3
  5022c8:	d9 81 88 01 00 00    	fld    DWORD PTR [ecx+0x188]
  5022ce:	83 ec 0c             	sub    esp,0xc
  5022d1:	d9 e0                	fchs
  5022d3:	8d 44 24 2c          	lea    eax,[esp+0x2c]
  5022d7:	d9 5c 24 08          	fstp   DWORD PTR [esp+0x8]
  5022db:	d9 81 84 01 00 00    	fld    DWORD PTR [ecx+0x184]
  5022e1:	d9 e0                	fchs
  5022e3:	d9 5c 24 04          	fstp   DWORD PTR [esp+0x4]
  5022e7:	d9 81 80 01 00 00    	fld    DWORD PTR [ecx+0x180]
  5022ed:	d9 e0                	fchs
  5022ef:	d9 1c 24             	fstp   DWORD PTR [esp]
  5022f2:	50                   	push   eax
  5022f3:	e8 c8 a0 ff ff       	call   0x4fc3c0
  5022f8:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  5022fc:	83 c4 10             	add    esp,0x10
  5022ff:	e8 7c 28 2c 00       	call   0x7c4b80
  502304:	0f b7 c8             	movzx  ecx,ax
  502307:	89 4c 24 0c          	mov    DWORD PTR [esp+0xc],ecx
  50230b:	db 44 24 0c          	fild   DWORD PTR [esp+0xc]
  50230f:	d8 0d 58 49 89 00    	fmul   DWORD PTR ds:0x894958
  502315:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  502319:	e8 62 28 2c 00       	call   0x7c4b80
  50231e:	0f b7 d0             	movzx  edx,ax
  502321:	89 54 24 0c          	mov    DWORD PTR [esp+0xc],edx
  502325:	68 00 00 80 3f       	push   0x3f800000
  50232a:	83 ec 08             	sub    esp,0x8
  50232d:	db 44 24 18          	fild   DWORD PTR [esp+0x18]
  502331:	8d 84 3c 6c 01 00 00 	lea    eax,[esp+edi*1+0x16c]
  502338:	d8 0d 58 49 89 00    	fmul   DWORD PTR ds:0x894958
  50233e:	d8 05 a8 2f 89 00    	fadd   DWORD PTR ds:0x892fa8
  502344:	d9 c9                	fxch   st(1)
  502346:	d8 06                	fadd   DWORD PTR [esi]
  502348:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  50234c:	d8 46 04             	fadd   DWORD PTR [esi+0x4]
  50234f:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  502353:	d9 05 a8 2f 89 00    	fld    DWORD PTR ds:0x892fa8
  502359:	d8 64 24 30          	fsub   DWORD PTR [esp+0x30]
  50235d:	d9 5c 24 04          	fstp   DWORD PTR [esp+0x4]
  502361:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  502365:	d8 05 14 5b 89 00    	fadd   DWORD PTR ds:0x895b14
  50236b:	d9 1c 24             	fstp   DWORD PTR [esp]
  50236e:	50                   	push   eax
  50236f:	e8 ac 9f ff ff       	call   0x4fc320
  502374:	83 c4 10             	add    esp,0x10
  502377:	d9 46 14             	fld    DWORD PTR [esi+0x14]
  50237a:	c7 44 3c 3c 00 00 00 	mov    DWORD PTR [esp+edi*1+0x3c],0x0
  502381:	00 
  502382:	d9 c0                	fld    st(0)
  502384:	83 c7 10             	add    edi,0x10
  502387:	d8 4e 08             	fmul   DWORD PTR [esi+0x8]
  50238a:	83 c6 1c             	add    esi,0x1c
  50238d:	83 ff 30             	cmp    edi,0x30
  502390:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  502396:	d9 5c 3c 20          	fstp   DWORD PTR [esp+edi*1+0x20]
  50239a:	d9 c0                	fld    st(0)
  50239c:	d8 4e f0             	fmul   DWORD PTR [esi-0x10]
  50239f:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  5023a5:	d9 5c 3c 24          	fstp   DWORD PTR [esp+edi*1+0x24]
  5023a9:	d8 4e f4             	fmul   DWORD PTR [esi-0xc]
  5023ac:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  5023b2:	d9 5c 3c 28          	fstp   DWORD PTR [esp+edi*1+0x28]
  5023b6:	0f 8c c4 fd ff ff    	jl     0x502180
  5023bc:	8b 45 14             	mov    eax,DWORD PTR [ebp+0x14]
  5023bf:	85 c0                	test   eax,eax
  5023c1:	74 35                	je     0x5023f8
  5023c3:	50                   	push   eax
  5023c4:	8d 8c 24 04 04 00 00 	lea    ecx,[esp+0x404]
  5023cb:	51                   	push   ecx
  5023cc:	e8 6f bd 1b 00       	call   0x6be140
  5023d1:	83 c4 08             	add    esp,0x8
  5023d4:	8d b4 24 60 01 00 00 	lea    esi,[esp+0x160]
  5023db:	bf 03 00 00 00       	mov    edi,0x3
  5023e0:	56                   	push   esi
  5023e1:	8d 94 24 04 04 00 00 	lea    edx,[esp+0x404]
  5023e8:	52                   	push   edx
  5023e9:	56                   	push   esi
  5023ea:	e8 51 b5 1b 00       	call   0x6bd940
  5023ef:	83 c4 0c             	add    esp,0xc
  5023f2:	83 c6 10             	add    esi,0x10
  5023f5:	4f                   	dec    edi
  5023f6:	75 e8                	jne    0x5023e0
  5023f8:	33 f6                	xor    esi,esi
  5023fa:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  502400:	8d 84 34 60 01 00 00 	lea    eax,[esp+esi*1+0x160]
  502407:	50                   	push   eax
  502408:	8d 8c 34 94 02 00 00 	lea    ecx,[esp+esi*1+0x294]
  50240f:	51                   	push   ecx
  502410:	e8 7b d0 f5 ff       	call   0x45f490
  502415:	d9 44 34 3c          	fld    DWORD PTR [esp+esi*1+0x3c]
  502419:	d9 44 34 40          	fld    DWORD PTR [esp+esi*1+0x40]
  50241d:	8b 54 34 44          	mov    edx,DWORD PTR [esp+esi*1+0x44]
  502421:	d9 44 34 38          	fld    DWORD PTR [esp+esi*1+0x38]
  502425:	89 54 24 14          	mov    DWORD PTR [esp+0x14],edx
  502429:	d8 0d d0 9d 89 00    	fmul   DWORD PTR ds:0x899dd0
  50242f:	83 c6 10             	add    esi,0x10
  502432:	83 c4 08             	add    esp,0x8
  502435:	83 fe 30             	cmp    esi,0x30
  502438:	d9 5c 34 20          	fstp   DWORD PTR [esp+esi*1+0x20]
  50243c:	d9 c9                	fxch   st(1)
  50243e:	d8 0d d0 9d 89 00    	fmul   DWORD PTR ds:0x899dd0
  502444:	d9 5c 34 24          	fstp   DWORD PTR [esp+esi*1+0x24]
  502448:	d8 0d d0 9d 89 00    	fmul   DWORD PTR ds:0x899dd0
  50244e:	d9 5c 34 28          	fstp   DWORD PTR [esp+esi*1+0x28]
  502452:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  502456:	d8 0d d0 9d 89 00    	fmul   DWORD PTR ds:0x899dd0
  50245c:	d9 5c 34 2c          	fstp   DWORD PTR [esp+esi*1+0x2c]
  502460:	7c 9e                	jl     0x502400
  502462:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  502465:	8b 8c 24 90 02 00 00 	mov    ecx,DWORD PTR [esp+0x290]
  50246c:	8b 94 24 94 02 00 00 	mov    edx,DWORD PTR [esp+0x294]
  502473:	89 48 50             	mov    DWORD PTR [eax+0x50],ecx
  502476:	8b 8c 24 98 02 00 00 	mov    ecx,DWORD PTR [esp+0x298]
  50247d:	89 50 60             	mov    DWORD PTR [eax+0x60],edx
  502480:	8b 94 24 a0 02 00 00 	mov    edx,DWORD PTR [esp+0x2a0]
  502487:	89 48 70             	mov    DWORD PTR [eax+0x70],ecx
  50248a:	8b 8c 24 a4 02 00 00 	mov    ecx,DWORD PTR [esp+0x2a4]
  502491:	89 50 54             	mov    DWORD PTR [eax+0x54],edx
  502494:	8b 94 24 a8 02 00 00 	mov    edx,DWORD PTR [esp+0x2a8]
  50249b:	89 48 64             	mov    DWORD PTR [eax+0x64],ecx
  50249e:	8b 8c 24 b0 02 00 00 	mov    ecx,DWORD PTR [esp+0x2b0]
  5024a5:	89 50 74             	mov    DWORD PTR [eax+0x74],edx
  5024a8:	8b 94 24 b4 02 00 00 	mov    edx,DWORD PTR [esp+0x2b4]
  5024af:	89 48 58             	mov    DWORD PTR [eax+0x58],ecx
  5024b2:	8b 8c 24 b8 02 00 00 	mov    ecx,DWORD PTR [esp+0x2b8]
  5024b9:	89 50 68             	mov    DWORD PTR [eax+0x68],edx
  5024bc:	8b 54 24 30          	mov    edx,DWORD PTR [esp+0x30]
  5024c0:	89 48 78             	mov    DWORD PTR [eax+0x78],ecx
  5024c3:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  5024c7:	89 50 10             	mov    DWORD PTR [eax+0x10],edx
  5024ca:	8b 54 24 38          	mov    edx,DWORD PTR [esp+0x38]
  5024ce:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  5024d1:	8b 4c 24 40          	mov    ecx,DWORD PTR [esp+0x40]
  5024d5:	89 50 18             	mov    DWORD PTR [eax+0x18],edx
  5024d8:	8b 54 24 44          	mov    edx,DWORD PTR [esp+0x44]
  5024dc:	89 48 20             	mov    DWORD PTR [eax+0x20],ecx
  5024df:	8b 4c 24 48          	mov    ecx,DWORD PTR [esp+0x48]
  5024e3:	89 50 24             	mov    DWORD PTR [eax+0x24],edx
  5024e6:	8b 54 24 50          	mov    edx,DWORD PTR [esp+0x50]
  5024ea:	89 48 28             	mov    DWORD PTR [eax+0x28],ecx
  5024ed:	8b 4c 24 54          	mov    ecx,DWORD PTR [esp+0x54]
  5024f1:	89 50 30             	mov    DWORD PTR [eax+0x30],edx
  5024f4:	8b 54 24 58          	mov    edx,DWORD PTR [esp+0x58]
  5024f8:	5f                   	pop    edi
  5024f9:	5e                   	pop    esi
  5024fa:	89 48 34             	mov    DWORD PTR [eax+0x34],ecx
  5024fd:	89 50 38             	mov    DWORD PTR [eax+0x38],edx
  502500:	b8 01 00 00 00       	mov    eax,0x1
  502505:	5b                   	pop    ebx
  502506:	8b e5                	mov    esp,ebp
  502508:	5d                   	pop    ebp
  502509:	c3                   	ret
  50250a:	8b ff                	mov    edi,edi
  50250c:	93                   	xchg   ebx,eax
  50250d:	21 50 00             	and    DWORD PTR [eax+0x0],edx
  502510:	f7 21                	mul    DWORD PTR [ecx]
  502512:	50                   	push   eax
  502513:	00 a1 22 50 00 a1    	add    BYTE PTR [ecx-0x5effafde],ah
  502519:	22 50 00             	and    dl,BYTE PTR [eax+0x0]
  50251c:	c0 21 50             	shl    BYTE PTR [ecx],0x50
  50251f:	00 53 8b             	add    BYTE PTR [ebx-0x75],dl
  502522:	5c                   	pop    esp
  502523:	24 08                	and    al,0x8
  502525:	85 db                	test   ebx,ebx
  502527:	55                   	push   ebp
  502528:	56                   	push   esi
  502529:	74 4c                	je     0x502577
  50252b:	8b 74 24 18          	mov    esi,DWORD PTR [esp+0x18]
  50252f:	85 f6                	test   esi,esi
  502531:	74 44                	je     0x502577
  502533:	8b 6c 24 14          	mov    ebp,DWORD PTR [esp+0x14]
  502537:	85 ed                	test   ebp,ebp
  502539:	74 3c                	je     0x502577
  50253b:	57                   	push   edi
  50253c:	33 c0                	xor    eax,eax
  50253e:	b9 4c 00 00 00       	mov    ecx,0x4c
  502543:	8b fb                	mov    edi,ebx
  502545:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  502547:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50254b:	8b 7c 24 20          	mov    edi,DWORD PTR [esp+0x20]
  50254f:	50                   	push   eax
  502550:	57                   	push   edi
  502551:	56                   	push   esi
  502552:	53                   	push   ebx
  502553:	e8 d8 9f ff ff       	call   0x4fc530
  502558:	8b 4c 24 38          	mov    ecx,DWORD PTR [esp+0x38]
  50255c:	51                   	push   ecx
  50255d:	57                   	push   edi
  50255e:	56                   	push   esi
  50255f:	83 c6 30             	add    esi,0x30
  502562:	56                   	push   esi
  502563:	55                   	push   ebp
  502564:	53                   	push   ebx
  502565:	e8 c6 fb ff ff       	call   0x502130
  50256a:	83 c4 28             	add    esp,0x28
  50256d:	5f                   	pop    edi
  50256e:	5e                   	pop    esi
  50256f:	5d                   	pop    ebp
  502570:	b8 01 00 00 00       	mov    eax,0x1
  502575:	5b                   	pop    ebx
  502576:	c3                   	ret
  502577:	5e                   	pop    esi
  502578:	5d                   	pop    ebp
  502579:	33 c0                	xor    eax,eax
  50257b:	5b                   	pop    ebx
  50257c:	c3                   	ret
  50257d:	cc                   	int3
  50257e:	cc                   	int3
  50257f:	cc                   	int3
  502580:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  502584:	56                   	push   esi
  502585:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  502589:	57                   	push   edi
  50258a:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  50258e:	56                   	push   esi
  50258f:	50                   	push   eax
  502590:	57                   	push   edi
  502591:	e8 9a fa ff ff       	call   0x502030
  502596:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  50259a:	8b 54 24 20          	mov    edx,DWORD PTR [esp+0x20]
  50259e:	51                   	push   ecx
  50259f:	52                   	push   edx
  5025a0:	56                   	push   esi
  5025a1:	57                   	push   edi
  5025a2:	e8 89 9f ff ff       	call   0x4fc530
  5025a7:	83 c4 1c             	add    esp,0x1c
  5025aa:	5f                   	pop    edi
  5025ab:	b8 01 00 00 00       	mov    eax,0x1
  5025b0:	5e                   	pop    esi
  5025b1:	c3                   	ret
  5025b2:	cc                   	int3
  5025b3:	cc                   	int3
  5025b4:	cc                   	int3
  5025b5:	cc                   	int3
  5025b6:	cc                   	int3
  5025b7:	cc                   	int3
  5025b8:	cc                   	int3
  5025b9:	cc                   	int3
  5025ba:	cc                   	int3
  5025bb:	cc                   	int3
  5025bc:	cc                   	int3
  5025bd:	cc                   	int3
  5025be:	cc                   	int3
  5025bf:	cc                   	int3
  5025c0:	6a ff                	push   0xffffffff
  5025c2:	68 28 de 86 00       	push   0x86de28
  5025c7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  5025cd:	50                   	push   eax
  5025ce:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  5025d5:	51                   	push   ecx
  5025d6:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  5025da:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  5025de:	56                   	push   esi
  5025df:	8b f1                	mov    esi,ecx
  5025e1:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  5025e5:	50                   	push   eax
  5025e6:	51                   	push   ecx
  5025e7:	52                   	push   edx
  5025e8:	68 6d 80 c5 c7       	push   0xc7c5806d
  5025ed:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  5025f1:	e8 da 39 f5 ff       	call   0x455fd0
  5025f6:	83 c4 08             	add    esp,0x8
  5025f9:	50                   	push   eax
  5025fa:	8b ce                	mov    ecx,esi
  5025fc:	e8 7f fd f4 ff       	call   0x452380
  502601:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  502604:	85 c0                	test   eax,eax
  502606:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  50260d:	00 
  50260e:	75 0d                	jne    0x50261d
  502610:	6a 2c                	push   0x2c
  502612:	e8 99 43 12 00       	call   0x6269b0
  502617:	83 c4 04             	add    esp,0x4
  50261a:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  50261d:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  502621:	8b c6                	mov    eax,esi
  502623:	5e                   	pop    esi
  502624:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50262b:	83 c4 10             	add    esp,0x10
  50262e:	c2 0c 00             	ret    0xc
  502631:	cc                   	int3
  502632:	cc                   	int3
  502633:	cc                   	int3
  502634:	cc                   	int3
  502635:	cc                   	int3
  502636:	cc                   	int3
  502637:	cc                   	int3
  502638:	cc                   	int3
  502639:	cc                   	int3
  50263a:	cc                   	int3
  50263b:	cc                   	int3
  50263c:	cc                   	int3
  50263d:	cc                   	int3
  50263e:	cc                   	int3
  50263f:	cc                   	int3
  502640:	a1 60 28 8f 00       	mov    eax,ds:0x8f2860
  502645:	83 ec 7c             	sub    esp,0x7c
  502648:	85 c0                	test   eax,eax
  50264a:	0f 84 80 01 00 00    	je     0x5027d0
  502650:	a1 bc dc 90 00       	mov    eax,ds:0x90dcbc
  502655:	85 c0                	test   eax,eax
  502657:	0f 84 73 01 00 00    	je     0x5027d0
  50265d:	56                   	push   esi
  50265e:	57                   	push   edi
  50265f:	c7 05 60 28 8f 00 00 	mov    DWORD PTR ds:0x8f2860,0x0
  502666:	00 00 00 
  502669:	c7 44 24 2c 2a 69 6f 	mov    DWORD PTR [esp+0x2c],0x356f692a
  502670:	35 
  502671:	c7 44 24 30 ad b5 5a 	mov    DWORD PTR [esp+0x30],0xa95ab5ad
  502678:	a9 
  502679:	c7 44 24 34 69 ac 0d 	mov    DWORD PTR [esp+0x34],0xb60dac69
  502680:	b6 
  502681:	c7 44 24 38 ac e8 64 	mov    DWORD PTR [esp+0x38],0xd364e8ac
  502688:	d3 
  502689:	c7 44 24 3c b4 58 ea 	mov    DWORD PTR [esp+0x3c],0x30ea58b4
  502690:	30 
  502691:	c7 44 24 40 9c 35 ce 	mov    DWORD PTR [esp+0x40],0x35ce359c
  502698:	35 
  502699:	c7 44 24 44 7f f1 1b 	mov    DWORD PTR [esp+0x44],0xf51bf17f
  5026a0:	f5 
  5026a1:	c7 44 24 48 16 b8 e4 	mov    DWORD PTR [esp+0x48],0xdde4b816
  5026a8:	dd 
  5026a9:	c7 44 24 4c 58 1b c5 	mov    DWORD PTR [esp+0x4c],0x44c51b58
  5026b0:	44 
  5026b1:	c7 44 24 50 08 7a 00 	mov    DWORD PTR [esp+0x50],0x93007a08
  5026b8:	93 
  5026b9:	c7 44 24 54 54 e4 99 	mov    DWORD PTR [esp+0x54],0x299e454
  5026c0:	02 
  5026c1:	c7 44 24 58 d7 2a cb 	mov    DWORD PTR [esp+0x58],0x47cb2ad7
  5026c8:	47 
  5026c9:	c7 44 24 5c 22 f0 fa 	mov    DWORD PTR [esp+0x5c],0xe9faf022
  5026d0:	e9 
  5026d1:	c7 44 24 60 1c b8 f2 	mov    DWORD PTR [esp+0x60],0x4ff2b81c
  5026d8:	4f 
  5026d9:	c7 44 24 64 22 7a 14 	mov    DWORD PTR [esp+0x64],0x96147a22
  5026e0:	96 
  5026e1:	c7 44 24 68 81 c0 b7 	mov    DWORD PTR [esp+0x68],0x37b7c081
  5026e8:	37 
  5026e9:	c7 44 24 6c 0e 72 12 	mov    DWORD PTR [esp+0x6c],0x8412720e
  5026f0:	84 
  5026f1:	c7 44 24 70 6e dc 7f 	mov    DWORD PTR [esp+0x70],0x1e7fdc6e
  5026f8:	1e 
  5026f9:	c7 44 24 74 6e 95 fc 	mov    DWORD PTR [esp+0x74],0x20fc956e
  502700:	20 
  502701:	c7 44 24 78 bb c6 6f 	mov    DWORD PTR [esp+0x78],0xd06fc6bb
  502708:	d0 
  502709:	c7 44 24 7c 43 f9 79 	mov    DWORD PTR [esp+0x7c],0xbf79f943
  502710:	bf 
  502711:	c7 84 24 80 00 00 00 	mov    DWORD PTR [esp+0x80],0x55eaa808
  502718:	08 a8 ea 55 
  50271c:	be a4 24 8f 00       	mov    esi,0x8f24a4
  502721:	8d 7c 24 2c          	lea    edi,[esp+0x2c]
  502725:	8b 07                	mov    eax,DWORD PTR [edi]
  502727:	6a 00                	push   0x0
  502729:	6a 00                	push   0x0
  50272b:	50                   	push   eax
  50272c:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  502730:	e8 8b fe ff ff       	call   0x5025c0
  502735:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  502739:	8b c8                	mov    ecx,eax
  50273b:	8b 11                	mov    edx,DWORD PTR [ecx]
  50273d:	89 54 24 08          	mov    DWORD PTR [esp+0x8],edx
  502741:	d9 44 24 08          	fld    DWORD PTR [esp+0x8]
  502745:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  502748:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  50274e:	89 54 24 0c          	mov    DWORD PTR [esp+0xc],edx
  502752:	8b 51 08             	mov    edx,DWORD PTR [ecx+0x8]
  502755:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  502758:	d9 5e fc             	fstp   DWORD PTR [esi-0x4]
  50275b:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  50275f:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  502763:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  502769:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  50276d:	d9 1e                	fstp   DWORD PTR [esi]
  50276f:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  502773:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  502779:	d9 5e 04             	fstp   DWORD PTR [esi+0x4]
  50277c:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  502780:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  502786:	d9 5e 08             	fstp   DWORD PTR [esi+0x8]
  502789:	8b 50 20             	mov    edx,DWORD PTR [eax+0x20]
  50278c:	89 56 18             	mov    DWORD PTR [esi+0x18],edx
  50278f:	8b 48 14             	mov    ecx,DWORD PTR [eax+0x14]
  502792:	89 4e 14             	mov    DWORD PTR [esi+0x14],ecx
  502795:	8b 50 24             	mov    edx,DWORD PTR [eax+0x24]
  502798:	89 56 f8             	mov    DWORD PTR [esi-0x8],edx
  50279b:	8b 48 10             	mov    ecx,DWORD PTR [eax+0x10]
  50279e:	89 4e f4             	mov    DWORD PTR [esi-0xc],ecx
  5027a1:	8b 50 18             	mov    edx,DWORD PTR [eax+0x18]
  5027a4:	89 56 0c             	mov    DWORD PTR [esi+0xc],edx
  5027a7:	8b 48 28             	mov    ecx,DWORD PTR [eax+0x28]
  5027aa:	89 4e 10             	mov    DWORD PTR [esi+0x10],ecx
  5027ad:	8b 50 1c             	mov    edx,DWORD PTR [eax+0x1c]
  5027b0:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  5027b4:	89 56 1c             	mov    DWORD PTR [esi+0x1c],edx
  5027b7:	e8 74 7c f5 ff       	call   0x45a430
  5027bc:	83 c6 2c             	add    esi,0x2c
  5027bf:	83 c7 04             	add    edi,0x4
  5027c2:	81 fe 40 28 8f 00    	cmp    esi,0x8f2840
  5027c8:	0f 8c 57 ff ff ff    	jl     0x502725
  5027ce:	5f                   	pop    edi
  5027cf:	5e                   	pop    esi
  5027d0:	83 c4 7c             	add    esp,0x7c
  5027d3:	c3                   	ret
  5027d4:	cc                   	int3
  5027d5:	cc                   	int3
  5027d6:	cc                   	int3
  5027d7:	cc                   	int3
  5027d8:	cc                   	int3
  5027d9:	cc                   	int3
  5027da:	cc                   	int3
  5027db:	cc                   	int3
  5027dc:	cc                   	int3
  5027dd:	cc                   	int3
  5027de:	cc                   	int3
  5027df:	cc                   	int3
  5027e0:	8b c1                	mov    eax,ecx
  5027e2:	c3                   	ret
  5027e3:	cc                   	int3
  5027e4:	cc                   	int3
  5027e5:	cc                   	int3
  5027e6:	cc                   	int3
  5027e7:	cc                   	int3
  5027e8:	cc                   	int3
  5027e9:	cc                   	int3
  5027ea:	cc                   	int3
  5027eb:	cc                   	int3
  5027ec:	cc                   	int3
  5027ed:	cc                   	int3
  5027ee:	cc                   	int3
  5027ef:	cc                   	int3
  5027f0:	c3                   	ret
  5027f1:	cc                   	int3
  5027f2:	cc                   	int3
  5027f3:	cc                   	int3
  5027f4:	cc                   	int3
  5027f5:	cc                   	int3
  5027f6:	cc                   	int3
  5027f7:	cc                   	int3
  5027f8:	cc                   	int3
  5027f9:	cc                   	int3
  5027fa:	cc                   	int3
  5027fb:	cc                   	int3
  5027fc:	cc                   	int3
  5027fd:	cc                   	int3
  5027fe:	cc                   	int3
  5027ff:	cc                   	int3
  502800:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  502804:	50                   	push   eax
  502805:	b9 d0 74 91 00       	mov    ecx,0x9174d0
  50280a:	e8 b1 a0 ff ff       	call   0x4fc8c0
  50280f:	c3                   	ret
  502810:	c3                   	ret
  502811:	cc                   	int3
  502812:	cc                   	int3
  502813:	cc                   	int3
  502814:	cc                   	int3
  502815:	cc                   	int3
  502816:	cc                   	int3
  502817:	cc                   	int3
  502818:	cc                   	int3
  502819:	cc                   	int3
  50281a:	cc                   	int3
  50281b:	cc                   	int3
  50281c:	cc                   	int3
  50281d:	cc                   	int3
  50281e:	cc                   	int3
  50281f:	cc                   	int3
  502820:	a1 70 c1 91 00       	mov    eax,ds:0x91c170
  502825:	85 c0                	test   eax,eax
  502827:	74 05                	je     0x50282e
  502829:	83 c0 fc             	add    eax,0xfffffffc
  50282c:	eb 02                	jmp    0x502830
  50282e:	33 c0                	xor    eax,eax
  502830:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  502834:	b9 70 c1 91 00       	mov    ecx,0x91c170
  502839:	83 e9 04             	sub    ecx,0x4
  50283c:	8d 64 24 00          	lea    esp,[esp+0x0]
  502840:	3b c1                	cmp    eax,ecx
  502842:	74 15                	je     0x502859
  502844:	39 50 0c             	cmp    DWORD PTR [eax+0xc],edx
  502847:	74 15                	je     0x50285e
  502849:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50284c:	85 c0                	test   eax,eax
  50284e:	74 05                	je     0x502855
  502850:	83 c0 fc             	add    eax,0xfffffffc
  502853:	eb eb                	jmp    0x502840
  502855:	33 c0                	xor    eax,eax
  502857:	eb e7                	jmp    0x502840
  502859:	a1 e8 23 8f 00       	mov    eax,ds:0x8f23e8
  50285e:	c3                   	ret
  50285f:	cc                   	int3
  502860:	55                   	push   ebp
  502861:	8b ec                	mov    ebp,esp
  502863:	83 e4 f0             	and    esp,0xfffffff0
  502866:	83 ec 2c             	sub    esp,0x2c
  502869:	56                   	push   esi
  50286a:	8b f1                	mov    esi,ecx
  50286c:	8d 44 24 10          	lea    eax,[esp+0x10]
  502870:	50                   	push   eax
  502871:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  502875:	51                   	push   ecx
  502876:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  502879:	e8 f2 ec ff ff       	call   0x501570
  50287e:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  502881:	52                   	push   edx
  502882:	8d 44 24 14          	lea    eax,[esp+0x14]
  502886:	50                   	push   eax
  502887:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  50288b:	51                   	push   ecx
  50288c:	8b ce                	mov    ecx,esi
  50288e:	e8 1d ca 1c 00       	call   0x6cf2b0
  502893:	5e                   	pop    esi
  502894:	8b e5                	mov    esp,ebp
  502896:	5d                   	pop    ebp
  502897:	c2 08 00             	ret    0x8
  50289a:	cc                   	int3
  50289b:	cc                   	int3
  50289c:	cc                   	int3
  50289d:	cc                   	int3
  50289e:	cc                   	int3
  50289f:	cc                   	int3
  5028a0:	55                   	push   ebp
  5028a1:	8b ec                	mov    ebp,esp
  5028a3:	83 e4 f0             	and    esp,0xfffffff0
  5028a6:	83 ec 60             	sub    esp,0x60
  5028a9:	8b 49 40             	mov    ecx,DWORD PTR [ecx+0x40]
  5028ac:	33 d2                	xor    edx,edx
  5028ae:	3b ca                	cmp    ecx,edx
  5028b0:	0f 84 c3 00 00 00    	je     0x502979
  5028b6:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  5028b9:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  5028bd:	89 44 24 34          	mov    DWORD PTR [esp+0x34],eax
  5028c1:	89 44 24 48          	mov    DWORD PTR [esp+0x48],eax
  5028c5:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  5028c8:	d9 40 30             	fld    DWORD PTR [eax+0x30]
  5028cb:	89 54 24 50          	mov    DWORD PTR [esp+0x50],edx
  5028cf:	89 54 24 54          	mov    DWORD PTR [esp+0x54],edx
  5028d3:	89 54 24 58          	mov    DWORD PTR [esp+0x58],edx
  5028d7:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  5028db:	89 54 24 28          	mov    DWORD PTR [esp+0x28],edx
  5028df:	89 54 24 2c          	mov    DWORD PTR [esp+0x2c],edx
  5028e3:	89 54 24 30          	mov    DWORD PTR [esp+0x30],edx
  5028e7:	89 54 24 38          	mov    DWORD PTR [esp+0x38],edx
  5028eb:	89 54 24 3c          	mov    DWORD PTR [esp+0x3c],edx
  5028ef:	89 54 24 40          	mov    DWORD PTR [esp+0x40],edx
  5028f3:	89 54 24 44          	mov    DWORD PTR [esp+0x44],edx
  5028f7:	89 54 24 4c          	mov    DWORD PTR [esp+0x4c],edx
  5028fb:	c7 44 24 5c 00 00 80 	mov    DWORD PTR [esp+0x5c],0x3f800000
  502902:	3f 
  502903:	d8 61 40             	fsub   DWORD PTR [ecx+0x40]
  502906:	d9 40 34             	fld    DWORD PTR [eax+0x34]
  502909:	d8 61 44             	fsub   DWORD PTR [ecx+0x44]
  50290c:	d9 40 38             	fld    DWORD PTR [eax+0x38]
  50290f:	d8 61 48             	fsub   DWORD PTR [ecx+0x48]
  502912:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  502916:	d9 c9                	fxch   st(1)
  502918:	d8 4d 0c             	fmul   DWORD PTR [ebp+0xc]
  50291b:	d9 1c 24             	fstp   DWORD PTR [esp]
  50291e:	d8 4d 0c             	fmul   DWORD PTR [ebp+0xc]
  502921:	d9 5c 24 04          	fstp   DWORD PTR [esp+0x4]
  502925:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  502929:	d8 4d 0c             	fmul   DWORD PTR [ebp+0xc]
  50292c:	d9 04 24             	fld    DWORD PTR [esp]
  50292f:	d8 41 40             	fadd   DWORD PTR [ecx+0x40]
  502932:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  502936:	d8 41 44             	fadd   DWORD PTR [ecx+0x44]
  502939:	d9 ca                	fxch   st(2)
  50293b:	d8 41 48             	fadd   DWORD PTR [ecx+0x48]
  50293e:	89 50 30             	mov    DWORD PTR [eax+0x30],edx
  502941:	89 50 34             	mov    DWORD PTR [eax+0x34],edx
  502944:	89 50 38             	mov    DWORD PTR [eax+0x38],edx
  502947:	d9 5c 24 08          	fstp   DWORD PTR [esp+0x8]
  50294b:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  50294f:	8d 54 24 20          	lea    edx,[esp+0x20]
  502953:	52                   	push   edx
  502954:	d9 5c 24 54          	fstp   DWORD PTR [esp+0x54]
  502958:	50                   	push   eax
  502959:	50                   	push   eax
  50295a:	d9 5c 24 60          	fstp   DWORD PTR [esp+0x60]
  50295e:	89 4c 24 64          	mov    DWORD PTR [esp+0x64],ecx
  502962:	c7 44 24 68 00 00 80 	mov    DWORD PTR [esp+0x68],0x3f800000
  502969:	3f 
  50296a:	c7 40 3c 00 00 80 3f 	mov    DWORD PTR [eax+0x3c],0x3f800000
  502971:	e8 8a af 1b 00       	call   0x6bd900
  502976:	83 c4 0c             	add    esp,0xc
  502979:	8b e5                	mov    esp,ebp
  50297b:	5d                   	pop    ebp
  50297c:	c2 08 00             	ret    0x8
  50297f:	cc                   	int3
  502980:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  502984:	85 c0                	test   eax,eax
  502986:	74 05                	je     0x50298d
  502988:	83 c0 04             	add    eax,0x4
  50298b:	eb 02                	jmp    0x50298f
  50298d:	33 c0                	xor    eax,eax
  50298f:	8b 51 44             	mov    edx,DWORD PTR [ecx+0x44]
  502992:	83 c1 44             	add    ecx,0x44
  502995:	89 01                	mov    DWORD PTR [ecx],eax
  502997:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  50299a:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50299d:	89 10                	mov    DWORD PTR [eax],edx
  50299f:	e8 6c d0 1c 00       	call   0x6cfa10
  5029a4:	c2 04 00             	ret    0x4
  5029a7:	cc                   	int3
  5029a8:	cc                   	int3
  5029a9:	cc                   	int3
  5029aa:	cc                   	int3
  5029ab:	cc                   	int3
  5029ac:	cc                   	int3
  5029ad:	cc                   	int3
  5029ae:	cc                   	int3
  5029af:	cc                   	int3
  5029b0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5029b4:	85 c0                	test   eax,eax
  5029b6:	74 16                	je     0x5029ce
  5029b8:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5029bb:	83 c0 04             	add    eax,0x4
  5029be:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5029c1:	89 08                	mov    DWORD PTR [eax],ecx
  5029c3:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5029c6:	e8 45 d0 1c 00       	call   0x6cfa10
  5029cb:	c2 04 00             	ret    0x4
  5029ce:	33 c0                	xor    eax,eax
  5029d0:	8b 08                	mov    ecx,DWORD PTR [eax]
  5029d2:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5029d5:	89 08                	mov    DWORD PTR [eax],ecx
  5029d7:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5029da:	e8 31 d0 1c 00       	call   0x6cfa10
  5029df:	c2 04 00             	ret    0x4
  5029e2:	cc                   	int3
  5029e3:	cc                   	int3
  5029e4:	cc                   	int3
  5029e5:	cc                   	int3
  5029e6:	cc                   	int3
  5029e7:	cc                   	int3
  5029e8:	cc                   	int3
  5029e9:	cc                   	int3
  5029ea:	cc                   	int3
  5029eb:	cc                   	int3
  5029ec:	cc                   	int3
  5029ed:	cc                   	int3
  5029ee:	cc                   	int3
  5029ef:	cc                   	int3
  5029f0:	55                   	push   ebp
  5029f1:	8b ec                	mov    ebp,esp
  5029f3:	83 e4 f0             	and    esp,0xfffffff0
  5029f6:	81 ec b8 00 00 00    	sub    esp,0xb8
  5029fc:	56                   	push   esi
  5029fd:	8b f1                	mov    esi,ecx
  5029ff:	8b 46 40             	mov    eax,DWORD PTR [esi+0x40]
  502a02:	85 c0                	test   eax,eax
  502a04:	57                   	push   edi
  502a05:	c7 46 5c 00 00 00 00 	mov    DWORD PTR [esi+0x5c],0x0
  502a0c:	0f 84 c4 01 00 00    	je     0x502bd6
  502a12:	8b 0d 84 5f 91 00    	mov    ecx,DWORD PTR ds:0x915f84
  502a18:	8b 3d 88 5f 91 00    	mov    edi,DWORD PTR ds:0x915f88
  502a1e:	8d 91 30 01 00 00    	lea    edx,[ecx+0x130]
  502a24:	3b d7                	cmp    edx,edi
  502a26:	72 18                	jb     0x502a40
  502a28:	81 05 98 5f 91 00 30 	add    DWORD PTR ds:0x915f98,0x130
  502a2f:	01 00 00 
  502a32:	c7 05 94 5f 91 00 01 	mov    DWORD PTR ds:0x915f94,0x1
  502a39:	00 00 00 
  502a3c:	33 c9                	xor    ecx,ecx
  502a3e:	eb 06                	jmp    0x502a46
  502a40:	89 15 84 5f 91 00    	mov    DWORD PTR ds:0x915f84,edx
  502a46:	85 c9                	test   ecx,ecx
  502a48:	89 4e 5c             	mov    DWORD PTR [esi+0x5c],ecx
  502a4b:	0f 84 85 01 00 00    	je     0x502bd6
  502a51:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  502a54:	8b 50 28             	mov    edx,DWORD PTR [eax+0x28]
  502a57:	d9 40 18             	fld    DWORD PTR [eax+0x18]
  502a5a:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  502a5e:	d9 c9                	fxch   st(1)
  502a60:	56                   	push   esi
  502a61:	d8 0d 88 9c 89 00    	fmul   DWORD PTR ds:0x899c88
  502a67:	c7 44 24 30 00 00 80 	mov    DWORD PTR [esp+0x30],0x3f800000
  502a6e:	3f 
  502a6f:	d8 68 40             	fsubr  DWORD PTR [eax+0x40]
  502a72:	d9 5c 24 24          	fstp   DWORD PTR [esp+0x24]
  502a76:	d8 0d 88 9c 89 00    	fmul   DWORD PTR ds:0x899c88
  502a7c:	d8 68 44             	fsubr  DWORD PTR [eax+0x44]
  502a7f:	d9 5c 24 28          	fstp   DWORD PTR [esp+0x28]
  502a83:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  502a87:	d8 0d 88 9c 89 00    	fmul   DWORD PTR ds:0x899c88
  502a8d:	d8 68 48             	fsubr  DWORD PTR [eax+0x48]
  502a90:	8d 44 24 24          	lea    eax,[esp+0x24]
  502a94:	50                   	push   eax
  502a95:	d8 05 8c 9c 89 00    	fadd   DWORD PTR ds:0x899c8c
  502a9b:	68 c0 7f 98 00       	push   0x987fc0
  502aa0:	68 b0 7a 98 00       	push   0x987ab0
  502aa5:	68 b0 2a 8f 00       	push   0x8f2ab0
  502aaa:	51                   	push   ecx
  502aab:	d9 5c 24 40          	fstp   DWORD PTR [esp+0x40]
  502aaf:	e8 6c fa ff ff       	call   0x502520
  502ab4:	8d 8c 24 88 00 00 00 	lea    ecx,[esp+0x88]
  502abb:	51                   	push   ecx
  502abc:	8d 54 24 2c          	lea    edx,[esp+0x2c]
  502ac0:	52                   	push   edx
  502ac1:	8d 84 24 a0 00 00 00 	lea    eax,[esp+0xa0]
  502ac8:	68 a0 75 91 00       	push   0x9175a0
  502acd:	50                   	push   eax
  502ace:	c7 44 24 38 00 00 00 	mov    DWORD PTR [esp+0x38],0x0
  502ad5:	00 
  502ad6:	c7 44 24 3c 00 00 00 	mov    DWORD PTR [esp+0x3c],0x0
  502add:	00 
  502ade:	c7 44 24 40 00 00 00 	mov    DWORD PTR [esp+0x40],0x0
  502ae5:	00 
  502ae6:	c7 84 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],0x0
  502aed:	00 00 00 00 
  502af1:	c7 84 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],0x0
  502af8:	00 00 00 00 
  502afc:	c7 84 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],0x3f800000
  502b03:	00 00 80 3f 
  502b07:	e8 94 c5 1c 00       	call   0x6cf0a0
  502b0c:	8d 8c 24 a8 00 00 00 	lea    ecx,[esp+0xa8]
  502b13:	51                   	push   ecx
  502b14:	8d 54 24 5c          	lea    edx,[esp+0x5c]
  502b18:	52                   	push   edx
  502b19:	8b c1                	mov    eax,ecx
  502b1b:	50                   	push   eax
  502b1c:	c7 44 24 68 00 00 00 	mov    DWORD PTR [esp+0x68],0x0
  502b23:	00 
  502b24:	c7 44 24 6c 00 00 00 	mov    DWORD PTR [esp+0x6c],0x0
  502b2b:	00 
  502b2c:	c7 44 24 70 00 00 00 	mov    DWORD PTR [esp+0x70],0x0
  502b33:	00 
  502b34:	c7 44 24 74 00 00 00 	mov    DWORD PTR [esp+0x74],0x0
  502b3b:	00 
  502b3c:	c7 44 24 7c 00 00 00 	mov    DWORD PTR [esp+0x7c],0x0
  502b43:	00 
  502b44:	c7 84 24 80 00 00 00 	mov    DWORD PTR [esp+0x80],0x0
  502b4b:	00 00 00 00 
  502b4f:	c7 84 24 84 00 00 00 	mov    DWORD PTR [esp+0x84],0x0
  502b56:	00 00 00 00 
  502b5a:	c7 84 24 88 00 00 00 	mov    DWORD PTR [esp+0x88],0x0
  502b61:	00 00 00 00 
  502b65:	c7 84 24 90 00 00 00 	mov    DWORD PTR [esp+0x90],0x0
  502b6c:	00 00 00 00 
  502b70:	c7 84 24 94 00 00 00 	mov    DWORD PTR [esp+0x94],0x0
  502b77:	00 00 00 00 
  502b7b:	c7 84 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],0x0
  502b82:	00 00 00 00 
  502b86:	c7 84 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],0x0
  502b8d:	00 00 00 00 
  502b91:	c7 84 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],0x3f800000
  502b98:	00 00 80 3f 
  502b9c:	c7 44 24 64 00 00 80 	mov    DWORD PTR [esp+0x64],0x3f800000
  502ba3:	3f 
  502ba4:	c7 44 24 78 00 00 80 	mov    DWORD PTR [esp+0x78],0x3f800000
  502bab:	3f 
  502bac:	c7 84 24 8c 00 00 00 	mov    DWORD PTR [esp+0x8c],0x3f800000
  502bb3:	00 00 80 3f 
  502bb7:	e8 44 ad 1b 00       	call   0x6bd900
  502bbc:	8b 56 5c             	mov    edx,DWORD PTR [esi+0x5c]
  502bbf:	8d 8c 24 b4 00 00 00 	lea    ecx,[esp+0xb4]
  502bc6:	51                   	push   ecx
  502bc7:	81 c2 90 00 00 00    	add    edx,0x90
  502bcd:	52                   	push   edx
  502bce:	e8 0d 24 f4 ff       	call   0x444fe0
  502bd3:	83 c4 3c             	add    esp,0x3c
  502bd6:	5f                   	pop    edi
  502bd7:	5e                   	pop    esi
  502bd8:	8b e5                	mov    esp,ebp
  502bda:	5d                   	pop    ebp
  502bdb:	c3                   	ret
  502bdc:	cc                   	int3
  502bdd:	cc                   	int3
  502bde:	cc                   	int3
  502bdf:	cc                   	int3
  502be0:	a1 f8 73 91 00       	mov    eax,ds:0x9173f8
  502be5:	3d f8 73 91 00       	cmp    eax,0x9173f8
  502bea:	74 15                	je     0x502c01
  502bec:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  502bf0:	8b 50 14             	mov    edx,DWORD PTR [eax+0x14]
  502bf3:	39 4a 60             	cmp    DWORD PTR [edx+0x60],ecx
  502bf6:	74 0b                	je     0x502c03
  502bf8:	8b 00                	mov    eax,DWORD PTR [eax]
  502bfa:	3d f8 73 91 00       	cmp    eax,0x9173f8
  502bff:	75 ef                	jne    0x502bf0
  502c01:	33 c0                	xor    eax,eax
  502c03:	c3                   	ret
  502c04:	cc                   	int3
  502c05:	cc                   	int3
  502c06:	cc                   	int3
  502c07:	cc                   	int3
  502c08:	cc                   	int3
  502c09:	cc                   	int3
  502c0a:	cc                   	int3
  502c0b:	cc                   	int3
  502c0c:	cc                   	int3
  502c0d:	cc                   	int3
  502c0e:	cc                   	int3
  502c0f:	cc                   	int3
  502c10:	a1 78 c1 91 00       	mov    eax,ds:0x91c178
  502c15:	3d 78 c1 91 00       	cmp    eax,0x91c178
  502c1a:	74 12                	je     0x502c2e
  502c1c:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  502c20:	39 48 0c             	cmp    DWORD PTR [eax+0xc],ecx
  502c23:	74 0b                	je     0x502c30
  502c25:	8b 00                	mov    eax,DWORD PTR [eax]
  502c27:	3d 78 c1 91 00       	cmp    eax,0x91c178
  502c2c:	75 f2                	jne    0x502c20
  502c2e:	33 c0                	xor    eax,eax
  502c30:	c3                   	ret
  502c31:	cc                   	int3
  502c32:	cc                   	int3
  502c33:	cc                   	int3
  502c34:	cc                   	int3
  502c35:	cc                   	int3
  502c36:	cc                   	int3
  502c37:	cc                   	int3
  502c38:	cc                   	int3
  502c39:	cc                   	int3
  502c3a:	cc                   	int3
  502c3b:	cc                   	int3
  502c3c:	cc                   	int3
  502c3d:	cc                   	int3
  502c3e:	cc                   	int3
  502c3f:	cc                   	int3
  502c40:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  502c44:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  502c47:	8b 54 01 14          	mov    edx,DWORD PTR [ecx+eax*1+0x14]
  502c4b:	8d 4c 01 10          	lea    ecx,[ecx+eax*1+0x10]
  502c4f:	83 c0 10             	add    eax,0x10
  502c52:	8d 4c 0a 08          	lea    ecx,[edx+ecx*1+0x8]
  502c56:	8b 50 10             	mov    edx,DWORD PTR [eax+0x10]
  502c59:	85 d2                	test   edx,edx
  502c5b:	75 07                	jne    0x502c64
  502c5d:	c7 40 10 01 00 00 00 	mov    DWORD PTR [eax+0x10],0x1
  502c64:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  502c67:	8b 0d 7c c1 91 00    	mov    ecx,DWORD PTR ds:0x91c17c
  502c6d:	89 01                	mov    DWORD PTR [ecx],eax
  502c6f:	a3 7c c1 91 00       	mov    ds:0x91c17c,eax
  502c74:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  502c77:	c7 00 78 c1 91 00    	mov    DWORD PTR [eax],0x91c178
  502c7d:	c3                   	ret
  502c7e:	cc                   	int3
  502c7f:	cc                   	int3
  502c80:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  502c84:	85 c0                	test   eax,eax
  502c86:	53                   	push   ebx
  502c87:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  502c8b:	56                   	push   esi
  502c8c:	57                   	push   edi
  502c8d:	8b f1                	mov    esi,ecx
  502c8f:	75 07                	jne    0x502c98
  502c91:	85 db                	test   ebx,ebx
  502c93:	74 03                	je     0x502c98
  502c95:	8d 43 04             	lea    eax,[ebx+0x4]
  502c98:	8b 7c 24 1c          	mov    edi,DWORD PTR [esp+0x1c]
  502c9c:	85 ff                	test   edi,edi
  502c9e:	75 07                	jne    0x502ca7
  502ca0:	85 db                	test   ebx,ebx
  502ca2:	74 03                	je     0x502ca7
  502ca4:	8d 7b 20             	lea    edi,[ebx+0x20]
  502ca7:	85 c0                	test   eax,eax
  502ca9:	75 05                	jne    0x502cb0
  502cab:	b8 10 9e 89 00       	mov    eax,0x899e10
  502cb0:	85 ff                	test   edi,edi
  502cb2:	75 05                	jne    0x502cb9
  502cb4:	bf 10 9e 89 00       	mov    edi,0x899e10
  502cb9:	50                   	push   eax
  502cba:	e8 b1 ec f5 ff       	call   0x461970
  502cbf:	57                   	push   edi
  502cc0:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  502cc3:	e8 a8 ec f5 ff       	call   0x461970
  502cc8:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  502ccb:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  502cce:	50                   	push   eax
  502ccf:	89 5e 14             	mov    DWORD PTR [esi+0x14],ebx
  502cd2:	e8 19 df f5 ff       	call   0x460bf0
  502cd7:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  502cdb:	89 46 10             	mov    DWORD PTR [esi+0x10],eax
  502cde:	89 4e 18             	mov    DWORD PTR [esi+0x18],ecx
  502ce1:	c7 46 1c 00 00 00 00 	mov    DWORD PTR [esi+0x1c],0x0
  502ce8:	a1 fc 73 91 00       	mov    eax,ds:0x9173fc
  502ced:	89 30                	mov    DWORD PTR [eax],esi
  502cef:	83 c4 0c             	add    esp,0xc
  502cf2:	89 35 fc 73 91 00    	mov    DWORD PTR ds:0x9173fc,esi
  502cf8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  502cfb:	5f                   	pop    edi
  502cfc:	c7 06 f8 73 91 00    	mov    DWORD PTR [esi],0x9173f8
  502d02:	8b c6                	mov    eax,esi
  502d04:	5e                   	pop    esi
  502d05:	5b                   	pop    ebx
  502d06:	c2 10 00             	ret    0x10
  502d09:	cc                   	int3
  502d0a:	cc                   	int3
  502d0b:	cc                   	int3
  502d0c:	cc                   	int3
  502d0d:	cc                   	int3
  502d0e:	cc                   	int3
  502d0f:	cc                   	int3
  502d10:	56                   	push   esi
  502d11:	8b f1                	mov    esi,ecx
  502d13:	8b 06                	mov    eax,DWORD PTR [esi]
  502d15:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  502d18:	89 01                	mov    DWORD PTR [ecx],eax
  502d1a:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  502d1d:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  502d20:	50                   	push   eax
  502d21:	e8 5a ec f5 ff       	call   0x461980
  502d26:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  502d29:	51                   	push   ecx
  502d2a:	e8 51 ec f5 ff       	call   0x461980
  502d2f:	83 c4 08             	add    esp,0x8
  502d32:	5e                   	pop    esi
  502d33:	c3                   	ret
  502d34:	cc                   	int3
  502d35:	cc                   	int3
  502d36:	cc                   	int3
  502d37:	cc                   	int3
  502d38:	cc                   	int3
  502d39:	cc                   	int3
  502d3a:	cc                   	int3
  502d3b:	cc                   	int3
  502d3c:	cc                   	int3
  502d3d:	cc                   	int3
  502d3e:	cc                   	int3
  502d3f:	cc                   	int3
  502d40:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  502d44:	85 c0                	test   eax,eax
  502d46:	56                   	push   esi
  502d47:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  502d4b:	57                   	push   edi
  502d4c:	8b f9                	mov    edi,ecx
  502d4e:	75 27                	jne    0x502d77
  502d50:	8b 47 14             	mov    eax,DWORD PTR [edi+0x14]
  502d53:	85 c0                	test   eax,eax
  502d55:	74 3f                	je     0x502d96
  502d57:	8b 40 74             	mov    eax,DWORD PTR [eax+0x74]
  502d5a:	85 c0                	test   eax,eax
  502d5c:	74 38                	je     0x502d96
  502d5e:	8b 4f 18             	mov    ecx,DWORD PTR [edi+0x18]
  502d61:	8b 56 24             	mov    edx,DWORD PTR [esi+0x24]
  502d64:	6a 08                	push   0x8
  502d66:	6a 00                	push   0x0
  502d68:	51                   	push   ecx
  502d69:	50                   	push   eax
  502d6a:	52                   	push   edx
  502d6b:	e8 a0 84 ff ff       	call   0x4fb210
  502d70:	83 c4 14             	add    esp,0x14
  502d73:	85 c0                	test   eax,eax
  502d75:	74 1f                	je     0x502d96
  502d77:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  502d7a:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  502d7d:	8b 15 d8 a0 91 00    	mov    edx,DWORD PTR ds:0x91a0d8
  502d83:	25 ff 1f 00 00       	and    eax,0x1fff
  502d88:	42                   	inc    edx
  502d89:	05 dc a0 91 00       	add    eax,0x91a0dc
  502d8e:	89 15 d8 a0 91 00    	mov    DWORD PTR ds:0x91a0d8,edx
  502d94:	fe 00                	inc    BYTE PTR [eax]
  502d96:	8b 4e 2c             	mov    ecx,DWORD PTR [esi+0x2c]
  502d99:	85 c9                	test   ecx,ecx
  502d9b:	74 33                	je     0x502dd0
  502d9d:	8b 47 14             	mov    eax,DWORD PTR [edi+0x14]
  502da0:	85 c0                	test   eax,eax
  502da2:	74 25                	je     0x502dc9
  502da4:	8b 40 74             	mov    eax,DWORD PTR [eax+0x74]
  502da7:	85 c0                	test   eax,eax
  502da9:	74 1e                	je     0x502dc9
  502dab:	8b 57 18             	mov    edx,DWORD PTR [edi+0x18]
  502dae:	6a 08                	push   0x8
  502db0:	6a 00                	push   0x0
  502db2:	52                   	push   edx
  502db3:	50                   	push   eax
  502db4:	51                   	push   ecx
  502db5:	e8 56 84 ff ff       	call   0x4fb210
  502dba:	83 c4 14             	add    esp,0x14
  502dbd:	85 c0                	test   eax,eax
  502dbf:	74 08                	je     0x502dc9
  502dc1:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  502dc4:	89 46 6c             	mov    DWORD PTR [esi+0x6c],eax
  502dc7:	eb 0a                	jmp    0x502dd3
  502dc9:	33 c0                	xor    eax,eax
  502dcb:	89 46 6c             	mov    DWORD PTR [esi+0x6c],eax
  502dce:	eb 03                	jmp    0x502dd3
  502dd0:	89 76 6c             	mov    DWORD PTR [esi+0x6c],esi
  502dd3:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  502dd7:	50                   	push   eax
  502dd8:	8b ce                	mov    ecx,esi
  502dda:	89 7e 68             	mov    DWORD PTR [esi+0x68],edi
  502ddd:	c7 46 70 00 00 00 00 	mov    DWORD PTR [esi+0x70],0x0
  502de4:	c7 46 74 00 00 00 00 	mov    DWORD PTR [esi+0x74],0x0
  502deb:	e8 80 bf 1b 00       	call   0x6bed70
  502df0:	81 7e 24 4a 4f 99 66 	cmp    DWORD PTR [esi+0x24],0x66994f4a
  502df7:	c7 05 e4 5f 91 00 01 	mov    DWORD PTR ds:0x915fe4,0x1
  502dfe:	00 00 00 
  502e01:	75 06                	jne    0x502e09
  502e03:	89 35 40 60 91 00    	mov    DWORD PTR ds:0x916040,esi
  502e09:	5f                   	pop    edi
  502e0a:	5e                   	pop    esi
  502e0b:	c2 0c 00             	ret    0xc
  502e0e:	cc                   	int3
  502e0f:	cc                   	int3
  502e10:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  502e14:	85 c0                	test   eax,eax
  502e16:	56                   	push   esi
  502e17:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  502e1b:	75 27                	jne    0x502e44
  502e1d:	8b 41 14             	mov    eax,DWORD PTR [ecx+0x14]
  502e20:	85 c0                	test   eax,eax
  502e22:	74 43                	je     0x502e67
  502e24:	8b 40 74             	mov    eax,DWORD PTR [eax+0x74]
  502e27:	85 c0                	test   eax,eax
  502e29:	74 3c                	je     0x502e67
  502e2b:	8b 49 18             	mov    ecx,DWORD PTR [ecx+0x18]
  502e2e:	8b 56 24             	mov    edx,DWORD PTR [esi+0x24]
  502e31:	6a 08                	push   0x8
  502e33:	6a 00                	push   0x0
  502e35:	51                   	push   ecx
  502e36:	50                   	push   eax
  502e37:	52                   	push   edx
  502e38:	e8 d3 83 ff ff       	call   0x4fb210
  502e3d:	83 c4 14             	add    esp,0x14
  502e40:	85 c0                	test   eax,eax
  502e42:	74 23                	je     0x502e67
  502e44:	c7 40 04 00 00 00 00 	mov    DWORD PTR [eax+0x4],0x0
  502e4b:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  502e4e:	8b 15 d8 a0 91 00    	mov    edx,DWORD PTR ds:0x91a0d8
  502e54:	25 ff 1f 00 00       	and    eax,0x1fff
  502e59:	4a                   	dec    edx
  502e5a:	05 dc a0 91 00       	add    eax,0x91a0dc
  502e5f:	89 15 d8 a0 91 00    	mov    DWORD PTR ds:0x91a0d8,edx
  502e65:	fe 08                	dec    BYTE PTR [eax]
  502e67:	3b 35 40 60 91 00    	cmp    esi,DWORD PTR ds:0x916040
  502e6d:	5e                   	pop    esi
  502e6e:	75 0a                	jne    0x502e7a
  502e70:	c7 05 40 60 91 00 00 	mov    DWORD PTR ds:0x916040,0x0
  502e77:	00 00 00 
  502e7a:	c2 0c 00             	ret    0xc
  502e7d:	cc                   	int3
  502e7e:	cc                   	int3
  502e7f:	cc                   	int3
  502e80:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  502e84:	8b c2                	mov    eax,edx
  502e86:	25 ff 1f 00 00       	and    eax,0x1fff
  502e8b:	53                   	push   ebx
  502e8c:	8a 98 dc a0 91 00    	mov    bl,BYTE PTR [eax+0x91a0dc]
  502e92:	84 db                	test   bl,bl
  502e94:	5b                   	pop    ebx
  502e95:	74 40                	je     0x502ed7
  502e97:	8b 41 14             	mov    eax,DWORD PTR [ecx+0x14]
  502e9a:	85 c0                	test   eax,eax
  502e9c:	74 39                	je     0x502ed7
  502e9e:	8b 40 74             	mov    eax,DWORD PTR [eax+0x74]
  502ea1:	85 c0                	test   eax,eax
  502ea3:	74 32                	je     0x502ed7
  502ea5:	8b 49 18             	mov    ecx,DWORD PTR [ecx+0x18]
  502ea8:	6a 08                	push   0x8
  502eaa:	6a 00                	push   0x0
  502eac:	51                   	push   ecx
  502ead:	50                   	push   eax
  502eae:	52                   	push   edx
  502eaf:	e8 5c 83 ff ff       	call   0x4fb210
  502eb4:	83 c4 14             	add    esp,0x14
  502eb7:	85 c0                	test   eax,eax
  502eb9:	74 1c                	je     0x502ed7
  502ebb:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  502ebe:	85 c0                	test   eax,eax
  502ec0:	74 15                	je     0x502ed7
  502ec2:	8b 48 70             	mov    ecx,DWORD PTR [eax+0x70]
  502ec5:	85 c9                	test   ecx,ecx
  502ec7:	74 0e                	je     0x502ed7
  502ec9:	8b 48 3c             	mov    ecx,DWORD PTR [eax+0x3c]
  502ecc:	85 c9                	test   ecx,ecx
  502ece:	74 09                	je     0x502ed9
  502ed0:	8b 48 74             	mov    ecx,DWORD PTR [eax+0x74]
  502ed3:	85 c9                	test   ecx,ecx
  502ed5:	75 02                	jne    0x502ed9
  502ed7:	33 c0                	xor    eax,eax
  502ed9:	c2 04 00             	ret    0x4
  502edc:	cc                   	int3
  502edd:	cc                   	int3
  502ede:	cc                   	int3
  502edf:	cc                   	int3
  502ee0:	8b c1                	mov    eax,ecx
  502ee2:	c3                   	ret
  502ee3:	cc                   	int3
  502ee4:	cc                   	int3
  502ee5:	cc                   	int3
  502ee6:	cc                   	int3
  502ee7:	cc                   	int3
  502ee8:	cc                   	int3
  502ee9:	cc                   	int3
  502eea:	cc                   	int3
  502eeb:	cc                   	int3
  502eec:	cc                   	int3
  502eed:	cc                   	int3
  502eee:	cc                   	int3
  502eef:	cc                   	int3
  502ef0:	c3                   	ret
  502ef1:	cc                   	int3
  502ef2:	cc                   	int3
  502ef3:	cc                   	int3
  502ef4:	cc                   	int3
  502ef5:	cc                   	int3
  502ef6:	cc                   	int3
  502ef7:	cc                   	int3
  502ef8:	cc                   	int3
  502ef9:	cc                   	int3
  502efa:	cc                   	int3
  502efb:	cc                   	int3
  502efc:	cc                   	int3
  502efd:	cc                   	int3
  502efe:	cc                   	int3
  502eff:	cc                   	int3
  502f00:	c3                   	ret
  502f01:	cc                   	int3
  502f02:	cc                   	int3
  502f03:	cc                   	int3
  502f04:	cc                   	int3
  502f05:	cc                   	int3
  502f06:	cc                   	int3
  502f07:	cc                   	int3
  502f08:	cc                   	int3
  502f09:	cc                   	int3
  502f0a:	cc                   	int3
  502f0b:	cc                   	int3
  502f0c:	cc                   	int3
  502f0d:	cc                   	int3
  502f0e:	cc                   	int3
  502f0f:	cc                   	int3
  502f10:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  502f14:	8b c1                	mov    eax,ecx
  502f16:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  502f1a:	56                   	push   esi
  502f1b:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  502f1f:	57                   	push   edi
  502f20:	8b 7c 24 18          	mov    edi,DWORD PTR [esp+0x18]
  502f24:	85 ff                	test   edi,edi
  502f26:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  502f29:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  502f2d:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  502f30:	89 70 10             	mov    DWORD PTR [eax+0x10],esi
  502f33:	89 78 14             	mov    DWORD PTR [eax+0x14],edi
  502f36:	89 48 18             	mov    DWORD PTR [eax+0x18],ecx
  502f39:	7e 1b                	jle    0x502f56
  502f3b:	33 c9                	xor    ecx,ecx
  502f3d:	8d 49 00             	lea    ecx,[ecx+0x0]
  502f40:	8b 50 0c             	mov    edx,DWORD PTR [eax+0xc]
  502f43:	03 d1                	add    edx,ecx
  502f45:	89 72 28             	mov    DWORD PTR [edx+0x28],esi
  502f48:	8b 52 1c             	mov    edx,DWORD PTR [edx+0x1c]
  502f4b:	c1 e2 04             	shl    edx,0x4
  502f4e:	03 f2                	add    esi,edx
  502f50:	83 c1 34             	add    ecx,0x34
  502f53:	4f                   	dec    edi
  502f54:	75 ea                	jne    0x502f40
  502f56:	8b 0d 64 c1 91 00    	mov    ecx,DWORD PTR ds:0x91c164
  502f5c:	89 01                	mov    DWORD PTR [ecx],eax
  502f5e:	a3 64 c1 91 00       	mov    ds:0x91c164,eax
  502f63:	5f                   	pop    edi
  502f64:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  502f67:	c7 00 60 c1 91 00    	mov    DWORD PTR [eax],0x91c160
  502f6d:	5e                   	pop    esi
  502f6e:	c2 14 00             	ret    0x14
  502f71:	cc                   	int3
  502f72:	cc                   	int3
  502f73:	cc                   	int3
  502f74:	cc                   	int3
  502f75:	cc                   	int3
  502f76:	cc                   	int3
  502f77:	cc                   	int3
  502f78:	cc                   	int3
  502f79:	cc                   	int3
  502f7a:	cc                   	int3
  502f7b:	cc                   	int3
  502f7c:	cc                   	int3
  502f7d:	cc                   	int3
  502f7e:	cc                   	int3
  502f7f:	cc                   	int3
  502f80:	51                   	push   ecx
  502f81:	53                   	push   ebx
  502f82:	8b d9                	mov    ebx,ecx
  502f84:	8b 43 14             	mov    eax,DWORD PTR [ebx+0x14]
  502f87:	55                   	push   ebp
  502f88:	33 ed                	xor    ebp,ebp
  502f8a:	3b c5                	cmp    eax,ebp
  502f8c:	89 6c 24 08          	mov    DWORD PTR [esp+0x8],ebp
  502f90:	7e 48                	jle    0x502fda
  502f92:	56                   	push   esi
  502f93:	57                   	push   edi
  502f94:	8b 43 0c             	mov    eax,DWORD PTR [ebx+0xc]
  502f97:	8b 4c 28 28          	mov    ecx,DWORD PTR [eax+ebp*1+0x28]
  502f9b:	03 c5                	add    eax,ebp
  502f9d:	8b 40 1c             	mov    eax,DWORD PTR [eax+0x1c]
  502fa0:	85 c0                	test   eax,eax
  502fa2:	7e 21                	jle    0x502fc5
  502fa4:	8d 71 04             	lea    esi,[ecx+0x4]
  502fa7:	8b f8                	mov    edi,eax
  502fa9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  502fb0:	8b 0e                	mov    ecx,DWORD PTR [esi]
  502fb2:	85 c9                	test   ecx,ecx
  502fb4:	74 09                	je     0x502fbf
  502fb6:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  502fb9:	50                   	push   eax
  502fba:	e8 41 be 1b 00       	call   0x6bee00
  502fbf:	83 c6 10             	add    esi,0x10
  502fc2:	4f                   	dec    edi
  502fc3:	75 eb                	jne    0x502fb0
  502fc5:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  502fc9:	8b 4b 14             	mov    ecx,DWORD PTR [ebx+0x14]
  502fcc:	40                   	inc    eax
  502fcd:	83 c5 34             	add    ebp,0x34
  502fd0:	3b c1                	cmp    eax,ecx
  502fd2:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  502fd6:	7c bc                	jl     0x502f94
  502fd8:	5f                   	pop    edi
  502fd9:	5e                   	pop    esi
  502fda:	8b 03                	mov    eax,DWORD PTR [ebx]
  502fdc:	8b 5b 04             	mov    ebx,DWORD PTR [ebx+0x4]
  502fdf:	89 03                	mov    DWORD PTR [ebx],eax
  502fe1:	5d                   	pop    ebp
  502fe2:	89 58 04             	mov    DWORD PTR [eax+0x4],ebx
  502fe5:	5b                   	pop    ebx
  502fe6:	59                   	pop    ecx
  502fe7:	c3                   	ret
  502fe8:	cc                   	int3
  502fe9:	cc                   	int3
  502fea:	cc                   	int3
  502feb:	cc                   	int3
  502fec:	cc                   	int3
  502fed:	cc                   	int3
  502fee:	cc                   	int3
  502fef:	cc                   	int3
  502ff0:	83 ec 0c             	sub    esp,0xc
  502ff3:	8b c1                	mov    eax,ecx
  502ff5:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  502ff8:	53                   	push   ebx
  502ff9:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  502ffd:	8b 40 14             	mov    eax,DWORD PTR [eax+0x14]
  503000:	33 db                	xor    ebx,ebx
  503002:	3b c3                	cmp    eax,ebx
  503004:	0f 8e b5 00 00 00    	jle    0x5030bf
  50300a:	55                   	push   ebp
  50300b:	56                   	push   esi
  50300c:	57                   	push   edi
  50300d:	8d 79 1c             	lea    edi,[ecx+0x1c]
  503010:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  503014:	8b 07                	mov    eax,DWORD PTR [edi]
  503016:	3b c3                	cmp    eax,ebx
  503018:	8b 4f 0c             	mov    ecx,DWORD PTR [edi+0xc]
  50301b:	bd 01 00 00 00       	mov    ebp,0x1
  503020:	0f 8e 7e 00 00 00    	jle    0x5030a4
  503026:	8d 71 08             	lea    esi,[ecx+0x8]
  503029:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  50302d:	8d 49 00             	lea    ecx,[ecx+0x0]
  503030:	8b 46 f8             	mov    eax,DWORD PTR [esi-0x8]
  503033:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  503037:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  50303a:	8b d0                	mov    edx,eax
  50303c:	81 e2 ff 1f 00 00    	and    edx,0x1fff
  503042:	38 9a dc a0 91 00    	cmp    BYTE PTR [edx+0x91a0dc],bl
  503048:	74 45                	je     0x50308f
  50304a:	8b 51 14             	mov    edx,DWORD PTR [ecx+0x14]
  50304d:	3b d3                	cmp    edx,ebx
  50304f:	74 3e                	je     0x50308f
  503051:	8b 52 74             	mov    edx,DWORD PTR [edx+0x74]
  503054:	3b d3                	cmp    edx,ebx
  503056:	74 37                	je     0x50308f
  503058:	8b 49 18             	mov    ecx,DWORD PTR [ecx+0x18]
  50305b:	6a 08                	push   0x8
  50305d:	53                   	push   ebx
  50305e:	51                   	push   ecx
  50305f:	52                   	push   edx
  503060:	50                   	push   eax
  503061:	e8 aa 81 ff ff       	call   0x4fb210
  503066:	83 c4 14             	add    esp,0x14
  503069:	3b c3                	cmp    eax,ebx
  50306b:	74 22                	je     0x50308f
  50306d:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  503070:	3b cb                	cmp    ecx,ebx
  503072:	74 1b                	je     0x50308f
  503074:	39 59 70             	cmp    DWORD PTR [ecx+0x70],ebx
  503077:	74 16                	je     0x50308f
  503079:	39 59 3c             	cmp    DWORD PTR [ecx+0x3c],ebx
  50307c:	74 05                	je     0x503083
  50307e:	39 59 74             	cmp    DWORD PTR [ecx+0x74],ebx
  503081:	74 0c                	je     0x50308f
  503083:	89 4e fc             	mov    DWORD PTR [esi-0x4],ecx
  503086:	e8 55 bd 1b 00       	call   0x6bede0
  50308b:	89 06                	mov    DWORD PTR [esi],eax
  50308d:	eb 07                	jmp    0x503096
  50308f:	89 5e fc             	mov    DWORD PTR [esi-0x4],ebx
  503092:	89 1e                	mov    DWORD PTR [esi],ebx
  503094:	33 ed                	xor    ebp,ebp
  503096:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50309a:	83 c6 10             	add    esi,0x10
  50309d:	48                   	dec    eax
  50309e:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  5030a2:	75 8c                	jne    0x503030
  5030a4:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5030a8:	89 6f 10             	mov    DWORD PTR [edi+0x10],ebp
  5030ab:	89 5f 14             	mov    DWORD PTR [edi+0x14],ebx
  5030ae:	83 c7 34             	add    edi,0x34
  5030b1:	48                   	dec    eax
  5030b2:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  5030b6:	0f 85 58 ff ff ff    	jne    0x503014
  5030bc:	5f                   	pop    edi
  5030bd:	5e                   	pop    esi
  5030be:	5d                   	pop    ebp
  5030bf:	5b                   	pop    ebx
  5030c0:	83 c4 0c             	add    esp,0xc
  5030c3:	c3                   	ret
  5030c4:	cc                   	int3
  5030c5:	cc                   	int3
  5030c6:	cc                   	int3
  5030c7:	cc                   	int3
  5030c8:	cc                   	int3
  5030c9:	cc                   	int3
  5030ca:	cc                   	int3
  5030cb:	cc                   	int3
  5030cc:	cc                   	int3
  5030cd:	cc                   	int3
  5030ce:	cc                   	int3
  5030cf:	cc                   	int3
  5030d0:	a1 90 5e 92 00       	mov    eax,ds:0x925e90
  5030d5:	83 ec 18             	sub    esp,0x18
  5030d8:	83 f8 03             	cmp    eax,0x3
  5030db:	74 19                	je     0x5030f6
  5030dd:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  5030e3:	d9 05 70 59 92 00    	fld    DWORD PTR ds:0x925970
  5030e9:	da e9                	fucompp
  5030eb:	df e0                	fnstsw ax
  5030ed:	f6 c4 44             	test   ah,0x44
  5030f0:	0f 8b 02 01 00 00    	jnp    0x5031f8
  5030f6:	db 05 10 83 8f 00    	fild   DWORD PTR ds:0x8f8310
  5030fc:	53                   	push   ebx
  5030fd:	8b 1d 60 c1 91 00    	mov    ebx,DWORD PTR ds:0x91c160
  503103:	81 fb 60 c1 91 00    	cmp    ebx,0x91c160
  503109:	d8 0d f0 70 89 00    	fmul   DWORD PTR ds:0x8970f0
  50310f:	89 5c 24 04          	mov    DWORD PTR [esp+0x4],ebx
  503113:	d9 5c 24 0c          	fstp   DWORD PTR [esp+0xc]
  503117:	db 05 f4 82 8f 00    	fild   DWORD PTR ds:0x8f82f4
  50311d:	d8 0d f0 70 89 00    	fmul   DWORD PTR ds:0x8970f0
  503123:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  503127:	0f 84 ca 00 00 00    	je     0x5031f7
  50312d:	55                   	push   ebp
  50312e:	56                   	push   esi
  50312f:	57                   	push   edi
  503130:	eb 04                	jmp    0x503136
  503132:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  503136:	8b 43 14             	mov    eax,DWORD PTR [ebx+0x14]
  503139:	85 c0                	test   eax,eax
  50313b:	8b 6b 0c             	mov    ebp,DWORD PTR [ebx+0xc]
  50313e:	0f 8e 9f 00 00 00    	jle    0x5031e3
  503144:	83 c5 24             	add    ebp,0x24
  503147:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  50314b:	eb 03                	jmp    0x503150
  50314d:	8d 49 00             	lea    ecx,[ecx+0x0]
  503150:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  503153:	85 c0                	test   eax,eax
  503155:	74 7a                	je     0x5031d1
  503157:	8b 45 00             	mov    eax,DWORD PTR [ebp+0x0]
  50315a:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  50315e:	83 f8 01             	cmp    eax,0x1
  503161:	75 06                	jne    0x503169
  503163:	dd d8                	fstp   st(0)
  503165:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  503169:	8b 45 fc             	mov    eax,DWORD PTR [ebp-0x4]
  50316c:	8b 7d f8             	mov    edi,DWORD PTR [ebp-0x8]
  50316f:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  503173:	db 44 24 20          	fild   DWORD PTR [esp+0x20]
  503177:	d8 c9                	fmul   st,st(1)
  503179:	e8 02 1a 2c 00       	call   0x7c4b80
  50317e:	dd d8                	fstp   st(0)
  503180:	99                   	cdq
  503181:	f7 ff                	idiv   edi
  503183:	3b 55 0c             	cmp    edx,DWORD PTR [ebp+0xc]
  503186:	89 54 24 20          	mov    DWORD PTR [esp+0x20],edx
  50318a:	74 45                	je     0x5031d1
  50318c:	8b 4d 04             	mov    ecx,DWORD PTR [ebp+0x4]
  50318f:	33 f6                	xor    esi,esi
  503191:	85 ff                	test   edi,edi
  503193:	89 55 0c             	mov    DWORD PTR [ebp+0xc],edx
  503196:	89 4c 24 24          	mov    DWORD PTR [esp+0x24],ecx
  50319a:	7e 35                	jle    0x5031d1
  50319c:	8d 59 04             	lea    ebx,[ecx+0x4]
  50319f:	eb 0f                	jmp    0x5031b0
  5031a1:	8b 54 24 20          	mov    edx,DWORD PTR [esp+0x20]
  5031a5:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  5031a9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  5031b0:	8d 04 16             	lea    eax,[esi+edx*1]
  5031b3:	99                   	cdq
  5031b4:	f7 ff                	idiv   edi
  5031b6:	c1 e2 04             	shl    edx,0x4
  5031b9:	8b 4c 0a 08          	mov    ecx,DWORD PTR [edx+ecx*1+0x8]
  5031bd:	51                   	push   ecx
  5031be:	8b 0b                	mov    ecx,DWORD PTR [ebx]
  5031c0:	e8 5b bc 1b 00       	call   0x6bee20
  5031c5:	83 c3 10             	add    ebx,0x10
  5031c8:	46                   	inc    esi
  5031c9:	3b f7                	cmp    esi,edi
  5031cb:	7c d4                	jl     0x5031a1
  5031cd:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  5031d1:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5031d5:	83 c5 34             	add    ebp,0x34
  5031d8:	48                   	dec    eax
  5031d9:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  5031dd:	0f 85 6d ff ff ff    	jne    0x503150
  5031e3:	8b 03                	mov    eax,DWORD PTR [ebx]
  5031e5:	3d 60 c1 91 00       	cmp    eax,0x91c160
  5031ea:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  5031ee:	0f 85 3e ff ff ff    	jne    0x503132
  5031f4:	5f                   	pop    edi
  5031f5:	5e                   	pop    esi
  5031f6:	5d                   	pop    ebp
  5031f7:	5b                   	pop    ebx
  5031f8:	83 c4 18             	add    esp,0x18
  5031fb:	c3                   	ret
  5031fc:	cc                   	int3
  5031fd:	cc                   	int3
  5031fe:	cc                   	int3
  5031ff:	cc                   	int3
  503200:	56                   	push   esi
  503201:	8b 35 60 c1 91 00    	mov    esi,DWORD PTR ds:0x91c160
  503207:	81 fe 60 c1 91 00    	cmp    esi,0x91c160
  50320d:	57                   	push   edi
  50320e:	74 27                	je     0x503237
  503210:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  503214:	8b 56 14             	mov    edx,DWORD PTR [esi+0x14]
  503217:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  50321a:	33 c9                	xor    ecx,ecx
  50321c:	85 d2                	test   edx,edx
  50321e:	7e 0d                	jle    0x50322d
  503220:	39 78 18             	cmp    DWORD PTR [eax+0x18],edi
  503223:	74 14                	je     0x503239
  503225:	83 c0 34             	add    eax,0x34
  503228:	41                   	inc    ecx
  503229:	3b ca                	cmp    ecx,edx
  50322b:	7c f3                	jl     0x503220
  50322d:	8b 36                	mov    esi,DWORD PTR [esi]
  50322f:	81 fe 60 c1 91 00    	cmp    esi,0x91c160
  503235:	75 dd                	jne    0x503214
  503237:	33 c0                	xor    eax,eax
  503239:	5f                   	pop    edi
  50323a:	5e                   	pop    esi
  50323b:	c3                   	ret
  50323c:	cc                   	int3
  50323d:	cc                   	int3
  50323e:	cc                   	int3
  50323f:	cc                   	int3
  503240:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  503244:	8b 48 40             	mov    ecx,DWORD PTR [eax+0x40]
  503247:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50324b:	8b 42 0c             	mov    eax,DWORD PTR [edx+0xc]
  50324e:	53                   	push   ebx
  50324f:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  503253:	56                   	push   esi
  503254:	57                   	push   edi
  503255:	8b 79 70             	mov    edi,DWORD PTR [ecx+0x70]
  503258:	03 c3                	add    eax,ebx
  50325a:	8d b0 64 ff ff ff    	lea    esi,[eax-0x9c]
  503260:	6a 00                	push   0x0
  503262:	83 c0 e0             	add    eax,0xffffffe0
  503265:	50                   	push   eax
  503266:	56                   	push   esi
  503267:	8b cf                	mov    ecx,edi
  503269:	e8 d2 fa ff ff       	call   0x502d40
  50326e:	8b 56 34             	mov    edx,DWORD PTR [esi+0x34]
  503271:	83 fa ff             	cmp    edx,0xffffffff
  503274:	8b 4e 30             	mov    ecx,DWORD PTR [esi+0x30]
  503277:	74 15                	je     0x50328e
  503279:	8b 46 3c             	mov    eax,DWORD PTR [esi+0x3c]
  50327c:	03 c2                	add    eax,edx
  50327e:	2b c1                	sub    eax,ecx
  503280:	50                   	push   eax
  503281:	51                   	push   ecx
  503282:	53                   	push   ebx
  503283:	8b cf                	mov    ecx,edi
  503285:	e8 26 9b ff ff       	call   0x4fcdb0
  50328a:	5f                   	pop    edi
  50328b:	5e                   	pop    esi
  50328c:	5b                   	pop    ebx
  50328d:	c3                   	ret
  50328e:	8b 46 38             	mov    eax,DWORD PTR [esi+0x38]
  503291:	03 c1                	add    eax,ecx
  503293:	2b c1                	sub    eax,ecx
  503295:	50                   	push   eax
  503296:	51                   	push   ecx
  503297:	53                   	push   ebx
  503298:	8b cf                	mov    ecx,edi
  50329a:	e8 11 9b ff ff       	call   0x4fcdb0
  50329f:	5f                   	pop    edi
  5032a0:	5e                   	pop    esi
  5032a1:	5b                   	pop    ebx
  5032a2:	c3                   	ret
  5032a3:	cc                   	int3
  5032a4:	cc                   	int3
  5032a5:	cc                   	int3
  5032a6:	cc                   	int3
  5032a7:	cc                   	int3
  5032a8:	cc                   	int3
  5032a9:	cc                   	int3
  5032aa:	cc                   	int3
  5032ab:	cc                   	int3
  5032ac:	cc                   	int3
  5032ad:	cc                   	int3
  5032ae:	cc                   	int3
  5032af:	cc                   	int3
  5032b0:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  5032b4:	8b 48 40             	mov    ecx,DWORD PTR [eax+0x40]
  5032b7:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5032bb:	8b 42 0c             	mov    eax,DWORD PTR [edx+0xc]
  5032be:	53                   	push   ebx
  5032bf:	55                   	push   ebp
  5032c0:	8b 69 70             	mov    ebp,DWORD PTR [ecx+0x70]
  5032c3:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  5032c7:	8b 5c 08 94          	mov    ebx,DWORD PTR [eax+ecx*1-0x6c]
  5032cb:	56                   	push   esi
  5032cc:	8d b4 08 64 ff ff ff 	lea    esi,[eax+ecx*1-0x9c]
  5032d3:	8b 46 34             	mov    eax,DWORD PTR [esi+0x34]
  5032d6:	83 f8 ff             	cmp    eax,0xffffffff
  5032d9:	57                   	push   edi
  5032da:	74 07                	je     0x5032e3
  5032dc:	8b 7e 3c             	mov    edi,DWORD PTR [esi+0x3c]
  5032df:	03 f8                	add    edi,eax
  5032e1:	eb 05                	jmp    0x5032e8
  5032e3:	8b 7e 38             	mov    edi,DWORD PTR [esi+0x38]
  5032e6:	03 fb                	add    edi,ebx
  5032e8:	56                   	push   esi
  5032e9:	e8 a2 83 ff ff       	call   0x4fb690
  5032ee:	83 c4 04             	add    esp,0x4
  5032f1:	2b fb                	sub    edi,ebx
  5032f3:	57                   	push   edi
  5032f4:	53                   	push   ebx
  5032f5:	8b cd                	mov    ecx,ebp
  5032f7:	e8 a4 9b ff ff       	call   0x4fcea0
  5032fc:	8b 45 14             	mov    eax,DWORD PTR [ebp+0x14]
  5032ff:	33 ff                	xor    edi,edi
  503301:	3b c7                	cmp    eax,edi
  503303:	74 3e                	je     0x503343
  503305:	8b 40 74             	mov    eax,DWORD PTR [eax+0x74]
  503308:	3b c7                	cmp    eax,edi
  50330a:	74 37                	je     0x503343
  50330c:	8b 55 18             	mov    edx,DWORD PTR [ebp+0x18]
  50330f:	6a 08                	push   0x8
  503311:	57                   	push   edi
  503312:	52                   	push   edx
  503313:	50                   	push   eax
  503314:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  503317:	50                   	push   eax
  503318:	e8 f3 7e ff ff       	call   0x4fb210
  50331d:	83 c4 14             	add    esp,0x14
  503320:	3b c7                	cmp    eax,edi
  503322:	74 1f                	je     0x503343
  503324:	89 78 04             	mov    DWORD PTR [eax+0x4],edi
  503327:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  50332a:	8b 2d d8 a0 91 00    	mov    ebp,DWORD PTR ds:0x91a0d8
  503330:	25 ff 1f 00 00       	and    eax,0x1fff
  503335:	4d                   	dec    ebp
  503336:	05 dc a0 91 00       	add    eax,0x91a0dc
  50333b:	89 2d d8 a0 91 00    	mov    DWORD PTR ds:0x91a0d8,ebp
  503341:	fe 08                	dec    BYTE PTR [eax]
  503343:	3b 35 40 60 91 00    	cmp    esi,DWORD PTR ds:0x916040
  503349:	75 06                	jne    0x503351
  50334b:	89 3d 40 60 91 00    	mov    DWORD PTR ds:0x916040,edi
  503351:	5f                   	pop    edi
  503352:	5e                   	pop    esi
  503353:	5d                   	pop    ebp
  503354:	5b                   	pop    ebx
  503355:	c3                   	ret
  503356:	cc                   	int3
  503357:	cc                   	int3
  503358:	cc                   	int3
  503359:	cc                   	int3
  50335a:	cc                   	int3
  50335b:	cc                   	int3
  50335c:	cc                   	int3
  50335d:	cc                   	int3
  50335e:	cc                   	int3
  50335f:	cc                   	int3
  503360:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  503364:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  503368:	50                   	push   eax
  503369:	51                   	push   ecx
  50336a:	b9 98 a0 91 00       	mov    ecx,0x91a098
  50336f:	e8 4c dc ff ff       	call   0x500fc0
  503374:	c3                   	ret
  503375:	cc                   	int3
  503376:	cc                   	int3
  503377:	cc                   	int3
  503378:	cc                   	int3
  503379:	cc                   	int3
  50337a:	cc                   	int3
  50337b:	cc                   	int3
  50337c:	cc                   	int3
  50337d:	cc                   	int3
  50337e:	cc                   	int3
  50337f:	cc                   	int3
  503380:	56                   	push   esi
  503381:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  503385:	56                   	push   esi
  503386:	b9 98 a0 91 00       	mov    ecx,0x91a098
  50338b:	e8 10 dd ff ff       	call   0x5010a0
  503390:	85 c0                	test   eax,eax
  503392:	74 1e                	je     0x5033b2
  503394:	6a 08                	push   0x8
  503396:	e8 65 9b 14 00       	call   0x64cf00
  50339b:	83 c4 04             	add    esp,0x4
  50339e:	e8 0d f3 15 00       	call   0x6626b0
  5033a3:	56                   	push   esi
  5033a4:	b9 98 a0 91 00       	mov    ecx,0x91a098
  5033a9:	e8 f2 dc ff ff       	call   0x5010a0
  5033ae:	85 c0                	test   eax,eax
  5033b0:	75 e2                	jne    0x503394
  5033b2:	5e                   	pop    esi
  5033b3:	c3                   	ret
  5033b4:	cc                   	int3
  5033b5:	cc                   	int3
  5033b6:	cc                   	int3
  5033b7:	cc                   	int3
  5033b8:	cc                   	int3
  5033b9:	cc                   	int3
  5033ba:	cc                   	int3
  5033bb:	cc                   	int3
  5033bc:	cc                   	int3
  5033bd:	cc                   	int3
  5033be:	cc                   	int3
  5033bf:	cc                   	int3
  5033c0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5033c4:	50                   	push   eax
  5033c5:	b9 98 a0 91 00       	mov    ecx,0x91a098
  5033ca:	e8 81 dc ff ff       	call   0x501050
  5033cf:	c3                   	ret
  5033d0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5033d4:	50                   	push   eax
  5033d5:	b9 98 a0 91 00       	mov    ecx,0x91a098
  5033da:	e8 c1 dc ff ff       	call   0x5010a0
  5033df:	c3                   	ret
  5033e0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5033e4:	50                   	push   eax
  5033e5:	b9 98 a0 91 00       	mov    ecx,0x91a098
  5033ea:	e8 11 d7 ff ff       	call   0x500b00
  5033ef:	f7 d8                	neg    eax
  5033f1:	1b c0                	sbb    eax,eax
  5033f3:	f7 d8                	neg    eax
  5033f5:	c3                   	ret
  5033f6:	cc                   	int3
  5033f7:	cc                   	int3
  5033f8:	cc                   	int3
  5033f9:	cc                   	int3
  5033fa:	cc                   	int3
  5033fb:	cc                   	int3
  5033fc:	cc                   	int3
  5033fd:	cc                   	int3
  5033fe:	cc                   	int3
  5033ff:	cc                   	int3
  503400:	53                   	push   ebx
  503401:	55                   	push   ebp
  503402:	56                   	push   esi
  503403:	57                   	push   edi
  503404:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  503408:	85 ff                	test   edi,edi
  50340a:	0f 84 02 01 00 00    	je     0x503512
  503410:	8b c7                	mov    eax,edi
  503412:	25 ff 00 00 00       	and    eax,0xff
  503417:	8b 04 85 98 51 91 00 	mov    eax,DWORD PTR [eax*4+0x915198]
  50341e:	85 c0                	test   eax,eax
  503420:	74 09                	je     0x50342b
  503422:	39 78 24             	cmp    DWORD PTR [eax+0x24],edi
  503425:	0f 84 ff 00 00 00    	je     0x50352a
  50342b:	8b 35 f8 73 91 00    	mov    esi,DWORD PTR ds:0x9173f8
  503431:	81 fe f8 73 91 00    	cmp    esi,0x9173f8
  503437:	74 5e                	je     0x503497
  503439:	8b 6c 24 1c          	mov    ebp,DWORD PTR [esp+0x1c]
  50343d:	8b cf                	mov    ecx,edi
  50343f:	81 e1 ff 1f 00 00    	and    ecx,0x1fff
  503445:	8a 99 dc a0 91 00    	mov    bl,BYTE PTR [ecx+0x91a0dc]
  50344b:	eb 03                	jmp    0x503450
  50344d:	8d 49 00             	lea    ecx,[ecx+0x0]
  503450:	84 db                	test   bl,bl
  503452:	74 43                	je     0x503497
  503454:	85 ed                	test   ebp,ebp
  503456:	74 29                	je     0x503481
  503458:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  50345b:	85 c0                	test   eax,eax
  50345d:	74 2e                	je     0x50348d
  50345f:	8b 40 74             	mov    eax,DWORD PTR [eax+0x74]
  503462:	85 c0                	test   eax,eax
  503464:	74 27                	je     0x50348d
  503466:	8b 56 18             	mov    edx,DWORD PTR [esi+0x18]
  503469:	6a 08                	push   0x8
  50346b:	6a 00                	push   0x0
  50346d:	52                   	push   edx
  50346e:	50                   	push   eax
  50346f:	57                   	push   edi
  503470:	e8 9b 7d ff ff       	call   0x4fb210
  503475:	83 c4 14             	add    esp,0x14
  503478:	85 c0                	test   eax,eax
  50347a:	74 11                	je     0x50348d
  50347c:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50347f:	eb 08                	jmp    0x503489
  503481:	57                   	push   edi
  503482:	8b ce                	mov    ecx,esi
  503484:	e8 f7 f9 ff ff       	call   0x502e80
  503489:	85 c0                	test   eax,eax
  50348b:	75 35                	jne    0x5034c2
  50348d:	8b 36                	mov    esi,DWORD PTR [esi]
  50348f:	81 fe f8 73 91 00    	cmp    esi,0x9173f8
  503495:	75 b9                	jne    0x503450
  503497:	57                   	push   edi
  503498:	e8 83 7e 1c 00       	call   0x6cb320
  50349d:	83 c4 04             	add    esp,0x4
  5034a0:	85 c0                	test   eax,eax
  5034a2:	0f 85 82 00 00 00    	jne    0x50352a
  5034a8:	8b 0d a8 5f 91 00    	mov    ecx,DWORD PTR ds:0x915fa8
  5034ae:	85 c9                	test   ecx,ecx
  5034b0:	76 60                	jbe    0x503512
  5034b2:	39 3c 85 a0 59 91 00 	cmp    DWORD PTR [eax*4+0x9159a0],edi
  5034b9:	74 4c                	je     0x503507
  5034bb:	40                   	inc    eax
  5034bc:	3b c1                	cmp    eax,ecx
  5034be:	72 f2                	jb     0x5034b2
  5034c0:	eb 50                	jmp    0x503512
  5034c2:	8b 0e                	mov    ecx,DWORD PTR [esi]
  5034c4:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  5034c7:	89 0a                	mov    DWORD PTR [edx],ecx
  5034c9:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5034cc:	8b 0d f8 73 91 00    	mov    ecx,DWORD PTR ds:0x9173f8
  5034d2:	89 35 f8 73 91 00    	mov    DWORD PTR ds:0x9173f8,esi
  5034d8:	89 71 04             	mov    DWORD PTR [ecx+0x4],esi
  5034db:	89 0e                	mov    DWORD PTR [esi],ecx
  5034dd:	c7 46 04 f8 73 91 00 	mov    DWORD PTR [esi+0x4],0x9173f8
  5034e4:	8b 48 24             	mov    ecx,DWORD PTR [eax+0x24]
  5034e7:	5f                   	pop    edi
  5034e8:	81 e1 ff 00 00 00    	and    ecx,0xff
  5034ee:	c6 40 53 01          	mov    BYTE PTR [eax+0x53],0x1
  5034f2:	5e                   	pop    esi
  5034f3:	89 04 8d 98 51 91 00 	mov    DWORD PTR [ecx*4+0x915198],eax
  5034fa:	8b 50 24             	mov    edx,DWORD PTR [eax+0x24]
  5034fd:	5d                   	pop    ebp
  5034fe:	89 14 8d 98 55 91 00 	mov    DWORD PTR [ecx*4+0x915598],edx
  503505:	5b                   	pop    ebx
  503506:	c3                   	ret
  503507:	8b 04 85 30 5a 91 00 	mov    eax,DWORD PTR [eax*4+0x915a30]
  50350e:	85 c0                	test   eax,eax
  503510:	75 18                	jne    0x50352a
  503512:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  503516:	85 c0                	test   eax,eax
  503518:	74 0e                	je     0x503528
  50351a:	a1 40 60 91 00       	mov    eax,ds:0x916040
  50351f:	85 c0                	test   eax,eax
  503521:	75 07                	jne    0x50352a
  503523:	e8 f8 97 f5 ff       	call   0x45cd20
  503528:	33 c0                	xor    eax,eax
  50352a:	5f                   	pop    edi
  50352b:	5e                   	pop    esi
  50352c:	5d                   	pop    ebp
  50352d:	5b                   	pop    ebx
  50352e:	c3                   	ret
  50352f:	cc                   	int3
  503530:	8a 44 24 10          	mov    al,BYTE PTR [esp+0x10]
  503534:	84 c0                	test   al,al
  503536:	56                   	push   esi
  503537:	57                   	push   edi
  503538:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  50353c:	74 21                	je     0x50355f
  50353e:	3b 3d 40 60 91 00    	cmp    edi,DWORD PTR ds:0x916040
  503544:	75 53                	jne    0x503599
  503546:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50354a:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  50354e:	50                   	push   eax
  50354f:	e8 2c f9 ff ff       	call   0x502e80
  503554:	85 c0                	test   eax,eax
  503556:	74 41                	je     0x503599
  503558:	5f                   	pop    edi
  503559:	c6 40 53 01          	mov    BYTE PTR [eax+0x53],0x1
  50355d:	5e                   	pop    esi
  50355e:	c3                   	ret
  50355f:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  503563:	39 4f 68             	cmp    DWORD PTR [edi+0x68],ecx
  503566:	75 31                	jne    0x503599
  503568:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  50356c:	56                   	push   esi
  50356d:	e8 0e f9 ff ff       	call   0x502e80
  503572:	85 c0                	test   eax,eax
  503574:	75 23                	jne    0x503599
  503576:	50                   	push   eax
  503577:	50                   	push   eax
  503578:	56                   	push   esi
  503579:	e8 82 fe ff ff       	call   0x503400
  50357e:	83 c4 0c             	add    esp,0xc
  503581:	85 c0                	test   eax,eax
  503583:	75 16                	jne    0x50359b
  503585:	8b 35 40 60 91 00    	mov    esi,DWORD PTR ds:0x916040
  50358b:	85 f6                	test   esi,esi
  50358d:	75 05                	jne    0x503594
  50358f:	e8 8c 97 f5 ff       	call   0x45cd20
  503594:	5f                   	pop    edi
  503595:	8b c6                	mov    eax,esi
  503597:	5e                   	pop    esi
  503598:	c3                   	ret
  503599:	8b c7                	mov    eax,edi
  50359b:	5f                   	pop    edi
  50359c:	5e                   	pop    esi
  50359d:	c3                   	ret
  50359e:	cc                   	int3
  50359f:	cc                   	int3
  5035a0:	8a 44 24 10          	mov    al,BYTE PTR [esp+0x10]
  5035a4:	84 c0                	test   al,al
  5035a6:	56                   	push   esi
  5035a7:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  5035ab:	57                   	push   edi
  5035ac:	74 1d                	je     0x5035cb
  5035ae:	85 f6                	test   esi,esi
  5035b0:	75 42                	jne    0x5035f4
  5035b2:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  5035b6:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  5035ba:	50                   	push   eax
  5035bb:	e8 c0 f8 ff ff       	call   0x502e80
  5035c0:	85 c0                	test   eax,eax
  5035c2:	74 30                	je     0x5035f4
  5035c4:	5f                   	pop    edi
  5035c5:	c6 40 53 01          	mov    BYTE PTR [eax+0x53],0x1
  5035c9:	5e                   	pop    esi
  5035ca:	c3                   	ret
  5035cb:	85 f6                	test   esi,esi
  5035cd:	74 25                	je     0x5035f4
  5035cf:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  5035d3:	39 4e 68             	cmp    DWORD PTR [esi+0x68],ecx
  5035d6:	75 1c                	jne    0x5035f4
  5035d8:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  5035dc:	57                   	push   edi
  5035dd:	e8 9e f8 ff ff       	call   0x502e80
  5035e2:	85 c0                	test   eax,eax
  5035e4:	75 0e                	jne    0x5035f4
  5035e6:	50                   	push   eax
  5035e7:	50                   	push   eax
  5035e8:	57                   	push   edi
  5035e9:	e8 12 fe ff ff       	call   0x503400
  5035ee:	83 c4 0c             	add    esp,0xc
  5035f1:	5f                   	pop    edi
  5035f2:	5e                   	pop    esi
  5035f3:	c3                   	ret
  5035f4:	5f                   	pop    edi
  5035f5:	8b c6                	mov    eax,esi
  5035f7:	5e                   	pop    esi
  5035f8:	c3                   	ret
  5035f9:	cc                   	int3
  5035fa:	cc                   	int3
  5035fb:	cc                   	int3
  5035fc:	cc                   	int3
  5035fd:	cc                   	int3
  5035fe:	cc                   	int3
  5035ff:	cc                   	int3
  503600:	a1 f8 73 91 00       	mov    eax,ds:0x9173f8
  503605:	3d f8 73 91 00       	cmp    eax,0x9173f8
  50360a:	74 16                	je     0x503622
  50360c:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  503610:	8b 48 18             	mov    ecx,DWORD PTR [eax+0x18]
  503613:	3b d1                	cmp    edx,ecx
  503615:	7c 0e                	jl     0x503625
  503617:	8b 00                	mov    eax,DWORD PTR [eax]
  503619:	2b d1                	sub    edx,ecx
  50361b:	3d f8 73 91 00       	cmp    eax,0x9173f8
  503620:	75 ee                	jne    0x503610
  503622:	33 c0                	xor    eax,eax
  503624:	c3                   	ret
  503625:	3b 50 18             	cmp    edx,DWORD PTR [eax+0x18]
  503628:	7d f8                	jge    0x503622
  50362a:	8b 40 14             	mov    eax,DWORD PTR [eax+0x14]
  50362d:	8b 48 74             	mov    ecx,DWORD PTR [eax+0x74]
  503630:	8b 44 d1 04          	mov    eax,DWORD PTR [ecx+edx*8+0x4]
  503634:	c3                   	ret
  503635:	cc                   	int3
  503636:	cc                   	int3
  503637:	cc                   	int3
  503638:	cc                   	int3
  503639:	cc                   	int3
  50363a:	cc                   	int3
  50363b:	cc                   	int3
  50363c:	cc                   	int3
  50363d:	cc                   	int3
  50363e:	cc                   	int3
  50363f:	cc                   	int3
  503640:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  503644:	56                   	push   esi
  503645:	6a 01                	push   0x1
  503647:	6a 00                	push   0x0
  503649:	50                   	push   eax
  50364a:	e8 b1 fd ff ff       	call   0x503400
  50364f:	8b f0                	mov    esi,eax
  503651:	83 c4 0c             	add    esp,0xc
  503654:	85 f6                	test   esi,esi
  503656:	75 02                	jne    0x50365a
  503658:	5e                   	pop    esi
  503659:	c3                   	ret
  50365a:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  50365e:	57                   	push   edi
  50365f:	8b 39                	mov    edi,DWORD PTR [ecx]
  503661:	8d 46 0c             	lea    eax,[esi+0xc]
  503664:	8b d0                	mov    edx,eax
  503666:	89 3a                	mov    DWORD PTR [edx],edi
  503668:	8b 79 04             	mov    edi,DWORD PTR [ecx+0x4]
  50366b:	89 7a 04             	mov    DWORD PTR [edx+0x4],edi
  50366e:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  503671:	89 7a 08             	mov    DWORD PTR [edx+0x8],edi
  503674:	8b 79 0c             	mov    edi,DWORD PTR [ecx+0xc]
  503677:	89 7a 0c             	mov    DWORD PTR [edx+0xc],edi
  50367a:	8b 79 10             	mov    edi,DWORD PTR [ecx+0x10]
  50367d:	89 7a 10             	mov    DWORD PTR [edx+0x10],edi
  503680:	8b 49 14             	mov    ecx,DWORD PTR [ecx+0x14]
  503683:	50                   	push   eax
  503684:	89 4a 14             	mov    DWORD PTR [edx+0x14],ecx
  503687:	e8 64 d5 f5 ff       	call   0x460bf0
  50368c:	83 c4 04             	add    esp,0x4
  50368f:	89 46 24             	mov    DWORD PTR [esi+0x24],eax
  503692:	5f                   	pop    edi
  503693:	b8 01 00 00 00       	mov    eax,0x1
  503698:	5e                   	pop    esi
  503699:	c3                   	ret
  50369a:	cc                   	int3
  50369b:	cc                   	int3
  50369c:	cc                   	int3
  50369d:	cc                   	int3
  50369e:	cc                   	int3
  50369f:	cc                   	int3
  5036a0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5036a4:	83 ec 18             	sub    esp,0x18
  5036a7:	53                   	push   ebx
  5036a8:	57                   	push   edi
  5036a9:	6a 01                	push   0x1
  5036ab:	6a 00                	push   0x0
  5036ad:	50                   	push   eax
  5036ae:	e8 4d fd ff ff       	call   0x503400
  5036b3:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  5036b7:	6a 01                	push   0x1
  5036b9:	6a 00                	push   0x0
  5036bb:	51                   	push   ecx
  5036bc:	8b f8                	mov    edi,eax
  5036be:	e8 3d fd ff ff       	call   0x503400
  5036c3:	83 c4 18             	add    esp,0x18
  5036c6:	85 ff                	test   edi,edi
  5036c8:	8b d8                	mov    ebx,eax
  5036ca:	0f 84 ae 00 00 00    	je     0x50377e
  5036d0:	85 db                	test   ebx,ebx
  5036d2:	0f 84 a6 00 00 00    	je     0x50377e
  5036d8:	8d 47 0c             	lea    eax,[edi+0xc]
  5036db:	8b d0                	mov    edx,eax
  5036dd:	8b 0a                	mov    ecx,DWORD PTR [edx]
  5036df:	89 4c 24 08          	mov    DWORD PTR [esp+0x8],ecx
  5036e3:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  5036e6:	89 4c 24 0c          	mov    DWORD PTR [esp+0xc],ecx
  5036ea:	8b 4a 08             	mov    ecx,DWORD PTR [edx+0x8]
  5036ed:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  5036f1:	8b 4a 0c             	mov    ecx,DWORD PTR [edx+0xc]
  5036f4:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  5036f8:	8b 4a 10             	mov    ecx,DWORD PTR [edx+0x10]
  5036fb:	8b 52 14             	mov    edx,DWORD PTR [edx+0x14]
  5036fe:	55                   	push   ebp
  5036ff:	89 4c 24 1c          	mov    DWORD PTR [esp+0x1c],ecx
  503703:	89 54 24 20          	mov    DWORD PTR [esp+0x20],edx
  503707:	56                   	push   esi
  503708:	8d 73 0c             	lea    esi,[ebx+0xc]
  50370b:	8b ce                	mov    ecx,esi
  50370d:	8b 29                	mov    ebp,DWORD PTR [ecx]
  50370f:	8b d0                	mov    edx,eax
  503711:	89 2a                	mov    DWORD PTR [edx],ebp
  503713:	8b 69 04             	mov    ebp,DWORD PTR [ecx+0x4]
  503716:	89 6a 04             	mov    DWORD PTR [edx+0x4],ebp
  503719:	8b 69 08             	mov    ebp,DWORD PTR [ecx+0x8]
  50371c:	89 6a 08             	mov    DWORD PTR [edx+0x8],ebp
  50371f:	8b 69 0c             	mov    ebp,DWORD PTR [ecx+0xc]
  503722:	89 6a 0c             	mov    DWORD PTR [edx+0xc],ebp
  503725:	8b 69 10             	mov    ebp,DWORD PTR [ecx+0x10]
  503728:	89 6a 10             	mov    DWORD PTR [edx+0x10],ebp
  50372b:	8b 49 14             	mov    ecx,DWORD PTR [ecx+0x14]
  50372e:	50                   	push   eax
  50372f:	89 4a 14             	mov    DWORD PTR [edx+0x14],ecx
  503732:	e8 b9 d4 f5 ff       	call   0x460bf0
  503737:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  50373b:	89 47 24             	mov    DWORD PTR [edi+0x24],eax
  50373e:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  503742:	8b d6                	mov    edx,esi
  503744:	89 02                	mov    DWORD PTR [edx],eax
  503746:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  50374a:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  50374d:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  503751:	89 42 08             	mov    DWORD PTR [edx+0x8],eax
  503754:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  503758:	89 4a 0c             	mov    DWORD PTR [edx+0xc],ecx
  50375b:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  50375f:	89 42 10             	mov    DWORD PTR [edx+0x10],eax
  503762:	56                   	push   esi
  503763:	89 4a 14             	mov    DWORD PTR [edx+0x14],ecx
  503766:	e8 85 d4 f5 ff       	call   0x460bf0
  50376b:	83 c4 08             	add    esp,0x8
  50376e:	5e                   	pop    esi
  50376f:	5d                   	pop    ebp
  503770:	89 43 24             	mov    DWORD PTR [ebx+0x24],eax
  503773:	5f                   	pop    edi
  503774:	b8 01 00 00 00       	mov    eax,0x1
  503779:	5b                   	pop    ebx
  50377a:	83 c4 18             	add    esp,0x18
  50377d:	c3                   	ret
  50377e:	5f                   	pop    edi
  50377f:	33 c0                	xor    eax,eax
  503781:	5b                   	pop    ebx
  503782:	83 c4 18             	add    esp,0x18
  503785:	c3                   	ret
  503786:	cc                   	int3
  503787:	cc                   	int3
  503788:	cc                   	int3
  503789:	cc                   	int3
  50378a:	cc                   	int3
  50378b:	cc                   	int3
  50378c:	cc                   	int3
  50378d:	cc                   	int3
  50378e:	cc                   	int3
  50378f:	cc                   	int3
  503790:	56                   	push   esi
  503791:	68 8c 9d 89 00       	push   0x899d8c
  503796:	e8 55 d4 f5 ff       	call   0x460bf0
  50379b:	83 c4 04             	add    esp,0x4
  50379e:	8b f0                	mov    esi,eax
  5037a0:	e8 fb 54 26 00       	call   0x768ca0
  5037a5:	83 f8 01             	cmp    eax,0x1
  5037a8:	75 0f                	jne    0x5037b9
  5037aa:	68 84 9d 89 00       	push   0x899d84
  5037af:	e8 3c d4 f5 ff       	call   0x460bf0
  5037b4:	83 c4 04             	add    esp,0x4
  5037b7:	8b f0                	mov    esi,eax
  5037b9:	56                   	push   esi
  5037ba:	e8 b1 9b ff ff       	call   0x4fd370
  5037bf:	6a 00                	push   0x0
  5037c1:	6a 01                	push   0x1
  5037c3:	68 b6 b4 be 47       	push   0x47beb4b6
  5037c8:	e8 33 fc ff ff       	call   0x503400
  5037cd:	6a 00                	push   0x0
  5037cf:	6a 01                	push   0x1
  5037d1:	68 59 6c d2 d4       	push   0xd4d26c59
  5037d6:	a3 18 5a 91 00       	mov    ds:0x915a18,eax
  5037db:	e8 20 fc ff ff       	call   0x503400
  5037e0:	6a 00                	push   0x0
  5037e2:	6a 01                	push   0x1
  5037e4:	68 2d b8 44 17       	push   0x1744b82d
  5037e9:	a3 1c 5a 91 00       	mov    ds:0x915a1c,eax
  5037ee:	e8 0d fc ff ff       	call   0x503400
  5037f3:	6a 00                	push   0x0
  5037f5:	6a 01                	push   0x1
  5037f7:	68 39 52 3c ad       	push   0xad3c5239
  5037fc:	a3 20 5a 91 00       	mov    ds:0x915a20,eax
  503801:	e8 fa fb ff ff       	call   0x503400
  503806:	6a 00                	push   0x0
  503808:	6a 01                	push   0x1
  50380a:	68 65 0a d8 d4       	push   0xd4d80a65
  50380f:	a3 24 5a 91 00       	mov    ds:0x915a24,eax
  503814:	e8 e7 fb ff ff       	call   0x503400
  503819:	83 c4 40             	add    esp,0x40
  50381c:	a3 28 5a 91 00       	mov    ds:0x915a28,eax
  503821:	5e                   	pop    esi
  503822:	c3                   	ret
  503823:	cc                   	int3
  503824:	cc                   	int3
  503825:	cc                   	int3
  503826:	cc                   	int3
  503827:	cc                   	int3
  503828:	cc                   	int3
  503829:	cc                   	int3
  50382a:	cc                   	int3
  50382b:	cc                   	int3
  50382c:	cc                   	int3
  50382d:	cc                   	int3
  50382e:	cc                   	int3
  50382f:	cc                   	int3
  503830:	55                   	push   ebp
  503831:	8b ec                	mov    ebp,esp
  503833:	83 e4 f0             	and    esp,0xfffffff0
  503836:	83 ec 4c             	sub    esp,0x4c
  503839:	8b 15 54 60 91 00    	mov    edx,DWORD PTR ds:0x916054
  50383f:	85 d2                	test   edx,edx
  503841:	56                   	push   esi
  503842:	0f 84 9c 01 00 00    	je     0x5039e4
  503848:	a1 2c 39 9b 00       	mov    eax,ds:0x9b392c
  50384d:	d9 80 70 01 00 00    	fld    DWORD PTR [eax+0x170]
  503853:	d9 80 74 01 00 00    	fld    DWORD PTR [eax+0x174]
  503859:	8b 80 78 01 00 00    	mov    eax,DWORD PTR [eax+0x178]
  50385f:	89 44 24 38          	mov    DWORD PTR [esp+0x38],eax
  503863:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  503867:	d8 4c 24 38          	fmul   DWORD PTR [esp+0x38]
  50386b:	a1 90 96 91 00       	mov    eax,ds:0x919690
  503870:	d9 c1                	fld    st(1)
  503872:	8b 48 40             	mov    ecx,DWORD PTR [eax+0x40]
  503875:	d8 ca                	fmul   st,st(2)
  503877:	89 4c 24 20          	mov    DWORD PTR [esp+0x20],ecx
  50387b:	8b 48 44             	mov    ecx,DWORD PTR [eax+0x44]
  50387e:	8b 40 48             	mov    eax,DWORD PTR [eax+0x48]
  503881:	de c1                	faddp  st(1),st
  503883:	89 4c 24 24          	mov    DWORD PTR [esp+0x24],ecx
  503887:	d9 c2                	fld    st(2)
  503889:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  50388d:	d8 cb                	fmul   st,st(3)
  50388f:	a1 18 60 91 00       	mov    eax,ds:0x916018
  503894:	83 f8 32             	cmp    eax,0x32
  503897:	de c1                	faddp  st(1),st
  503899:	d9 fa                	fsqrt
  50389b:	d8 3d 6c 09 89 00    	fdivr  DWORD PTR ds:0x89096c
  5038a1:	d9 54 24 0c          	fst    DWORD PTR [esp+0xc]
  5038a5:	d8 ca                	fmul   st,st(2)
  5038a7:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  5038ab:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  5038af:	d8 c9                	fmul   st,st(1)
  5038b1:	dd da                	fstp   st(2)
  5038b3:	dd d8                	fstp   st(0)
  5038b5:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  5038b9:	d8 4c 24 38          	fmul   DWORD PTR [esp+0x38]
  5038bd:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  5038c1:	d8 0d 90 9c 89 00    	fmul   DWORD PTR ds:0x899c90
  5038c7:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  5038cb:	d9 c9                	fxch   st(1)
  5038cd:	d8 0d 90 9c 89 00    	fmul   DWORD PTR ds:0x899c90
  5038d3:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  5038d7:	d8 0d 90 9c 89 00    	fmul   DWORD PTR ds:0x899c90
  5038dd:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  5038e1:	d8 44 24 20          	fadd   DWORD PTR [esp+0x20]
  5038e5:	d9 5c 24 40          	fstp   DWORD PTR [esp+0x40]
  5038e9:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  5038ed:	d8 44 24 24          	fadd   DWORD PTR [esp+0x24]
  5038f1:	d9 5c 24 44          	fstp   DWORD PTR [esp+0x44]
  5038f5:	d8 44 24 28          	fadd   DWORD PTR [esp+0x28]
  5038f9:	74 3c                	je     0x503937
  5038fb:	8d 0c 40             	lea    ecx,[eax+eax*2]
  5038fe:	c1 e1 04             	shl    ecx,0x4
  503901:	81 c1 78 6a 91 00    	add    ecx,0x916a78
  503907:	c7 04 85 a8 5a 91 00 	mov    DWORD PTR [eax*4+0x915aa8],0xfe
  50390e:	fe 00 00 00 
  503912:	40                   	inc    eax
  503913:	85 c9                	test   ecx,ecx
  503915:	a3 18 60 91 00       	mov    ds:0x916018,eax
  50391a:	74 1b                	je     0x503937
  50391c:	8b 74 24 40          	mov    esi,DWORD PTR [esp+0x40]
  503920:	d9 59 18             	fstp   DWORD PTR [ecx+0x18]
  503923:	89 71 10             	mov    DWORD PTR [ecx+0x10],esi
  503926:	8b 74 24 44          	mov    esi,DWORD PTR [esp+0x44]
  50392a:	c6 41 2d 02          	mov    BYTE PTR [ecx+0x2d],0x2
  50392e:	89 71 14             	mov    DWORD PTR [ecx+0x14],esi
  503931:	c6 41 2c 15          	mov    BYTE PTR [ecx+0x2c],0x15
  503935:	eb 02                	jmp    0x503939
  503937:	dd d8                	fstp   st(0)
  503939:	83 f8 32             	cmp    eax,0x32
  50393c:	d9 42 20             	fld    DWORD PTR [edx+0x20]
  50393f:	d9 42 24             	fld    DWORD PTR [edx+0x24]
  503942:	8b 4a 28             	mov    ecx,DWORD PTR [edx+0x28]
  503945:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  503949:	89 4c 24 38          	mov    DWORD PTR [esp+0x38],ecx
  50394d:	d8 ca                	fmul   st,st(2)
  50394f:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  503953:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  503957:	d8 c9                	fmul   st,st(1)
  503959:	dd da                	fstp   st(2)
  50395b:	dd d8                	fstp   st(0)
  50395d:	d9 44 24 0c          	fld    DWORD PTR [esp+0xc]
  503961:	d8 4c 24 38          	fmul   DWORD PTR [esp+0x38]
  503965:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  503969:	d8 0d 94 9c 89 00    	fmul   DWORD PTR ds:0x899c94
  50396f:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  503973:	d9 c9                	fxch   st(1)
  503975:	d8 0d 94 9c 89 00    	fmul   DWORD PTR ds:0x899c94
  50397b:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  50397f:	d8 0d 94 9c 89 00    	fmul   DWORD PTR ds:0x899c94
  503985:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  503989:	d8 44 24 20          	fadd   DWORD PTR [esp+0x20]
  50398d:	d9 5c 24 40          	fstp   DWORD PTR [esp+0x40]
  503991:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  503995:	d8 44 24 24          	fadd   DWORD PTR [esp+0x24]
  503999:	d9 5c 24 44          	fstp   DWORD PTR [esp+0x44]
  50399d:	d8 44 24 28          	fadd   DWORD PTR [esp+0x28]
  5039a1:	74 3f                	je     0x5039e2
  5039a3:	8d 0c 40             	lea    ecx,[eax+eax*2]
  5039a6:	c1 e1 04             	shl    ecx,0x4
  5039a9:	81 c1 78 6a 91 00    	add    ecx,0x916a78
  5039af:	c7 04 85 a8 5a 91 00 	mov    DWORD PTR [eax*4+0x915aa8],0xfc00f6
  5039b6:	f6 00 fc 00 
  5039ba:	40                   	inc    eax
  5039bb:	85 c9                	test   ecx,ecx
  5039bd:	a3 18 60 91 00       	mov    ds:0x916018,eax
  5039c2:	74 1e                	je     0x5039e2
  5039c4:	8b 54 24 40          	mov    edx,DWORD PTR [esp+0x40]
  5039c8:	d9 59 18             	fstp   DWORD PTR [ecx+0x18]
  5039cb:	8b 44 24 44          	mov    eax,DWORD PTR [esp+0x44]
  5039cf:	c6 41 2d 02          	mov    BYTE PTR [ecx+0x2d],0x2
  5039d3:	89 51 10             	mov    DWORD PTR [ecx+0x10],edx
  5039d6:	89 41 14             	mov    DWORD PTR [ecx+0x14],eax
  5039d9:	c6 41 2c 15          	mov    BYTE PTR [ecx+0x2c],0x15
  5039dd:	5e                   	pop    esi
  5039de:	8b e5                	mov    esp,ebp
  5039e0:	5d                   	pop    ebp
  5039e1:	c3                   	ret
  5039e2:	dd d8                	fstp   st(0)
  5039e4:	5e                   	pop    esi
  5039e5:	8b e5                	mov    esp,ebp
  5039e7:	5d                   	pop    ebp
  5039e8:	c3                   	ret
  5039e9:	cc                   	int3
  5039ea:	cc                   	int3
  5039eb:	cc                   	int3
  5039ec:	cc                   	int3
  5039ed:	cc                   	int3
  5039ee:	cc                   	int3
  5039ef:	cc                   	int3
  5039f0:	8b c1                	mov    eax,ecx
  5039f2:	33 c9                	xor    ecx,ecx
  5039f4:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  5039f7:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  5039fa:	89 48 18             	mov    DWORD PTR [eax+0x18],ecx
  5039fd:	89 48 20             	mov    DWORD PTR [eax+0x20],ecx
  503a00:	89 48 30             	mov    DWORD PTR [eax+0x30],ecx
  503a03:	89 48 34             	mov    DWORD PTR [eax+0x34],ecx
  503a06:	89 48 38             	mov    DWORD PTR [eax+0x38],ecx
  503a09:	89 48 40             	mov    DWORD PTR [eax+0x40],ecx
  503a0c:	89 08                	mov    DWORD PTR [eax],ecx
  503a0e:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  503a11:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  503a14:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  503a17:	89 48 58             	mov    DWORD PTR [eax+0x58],ecx
  503a1a:	89 48 54             	mov    DWORD PTR [eax+0x54],ecx
  503a1d:	89 48 50             	mov    DWORD PTR [eax+0x50],ecx
  503a20:	89 48 5c             	mov    DWORD PTR [eax+0x5c],ecx
  503a23:	89 48 60             	mov    DWORD PTR [eax+0x60],ecx
  503a26:	89 48 64             	mov    DWORD PTR [eax+0x64],ecx
  503a29:	66 89 48 68          	mov    WORD PTR [eax+0x68],cx
  503a2d:	66 89 48 6a          	mov    WORD PTR [eax+0x6a],cx
  503a31:	66 89 48 6c          	mov    WORD PTR [eax+0x6c],cx
  503a35:	88 48 6e             	mov    BYTE PTR [eax+0x6e],cl
  503a38:	88 48 6f             	mov    BYTE PTR [eax+0x6f],cl
  503a3b:	c3                   	ret
  503a3c:	cc                   	int3
  503a3d:	cc                   	int3
  503a3e:	cc                   	int3
  503a3f:	cc                   	int3
  503a40:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  503a44:	8d 81 80 03 00 00    	lea    eax,[ecx+0x380]
  503a4a:	56                   	push   esi
  503a4b:	8b 70 04             	mov    esi,DWORD PTR [eax+0x4]
  503a4e:	89 16                	mov    DWORD PTR [esi],edx
  503a50:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  503a53:	89 72 04             	mov    DWORD PTR [edx+0x4],esi
  503a56:	89 02                	mov    DWORD PTR [edx],eax
  503a58:	ff 81 88 03 00 00    	inc    DWORD PTR [ecx+0x388]
  503a5e:	5e                   	pop    esi
  503a5f:	c2 04 00             	ret    0x4
  503a62:	cc                   	int3
  503a63:	cc                   	int3
  503a64:	cc                   	int3
  503a65:	cc                   	int3
  503a66:	cc                   	int3
  503a67:	cc                   	int3
  503a68:	cc                   	int3
  503a69:	cc                   	int3
  503a6a:	cc                   	int3
  503a6b:	cc                   	int3
  503a6c:	cc                   	int3
  503a6d:	cc                   	int3
  503a6e:	cc                   	int3
  503a6f:	cc                   	int3
  503a70:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  503a74:	8b 02                	mov    eax,DWORD PTR [edx]
  503a76:	8b 52 04             	mov    edx,DWORD PTR [edx+0x4]
  503a79:	89 02                	mov    DWORD PTR [edx],eax
  503a7b:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  503a7e:	ff 89 88 03 00 00    	dec    DWORD PTR [ecx+0x388]
  503a84:	c2 04 00             	ret    0x4
  503a87:	cc                   	int3
  503a88:	cc                   	int3
  503a89:	cc                   	int3
  503a8a:	cc                   	int3
  503a8b:	cc                   	int3
  503a8c:	cc                   	int3
  503a8d:	cc                   	int3
  503a8e:	cc                   	int3
  503a8f:	cc                   	int3
  503a90:	33 c0                	xor    eax,eax
  503a92:	66 39 41 1c          	cmp    WORD PTR [ecx+0x1c],ax
  503a96:	74 17                	je     0x503aaf
  503a98:	8d 51 08             	lea    edx,[ecx+0x8]
  503a9b:	8b 0a                	mov    ecx,DWORD PTR [edx]
  503a9d:	3b ca                	cmp    ecx,edx
  503a9f:	74 0e                	je     0x503aaf
  503aa1:	56                   	push   esi
  503aa2:	0f b7 71 1c          	movzx  esi,WORD PTR [ecx+0x1c]
  503aa6:	8b 09                	mov    ecx,DWORD PTR [ecx]
  503aa8:	03 c6                	add    eax,esi
  503aaa:	3b ca                	cmp    ecx,edx
  503aac:	75 f4                	jne    0x503aa2
  503aae:	5e                   	pop    esi
  503aaf:	c3                   	ret
  503ab0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  503ab4:	8b 42 18             	mov    eax,DWORD PTR [edx+0x18]
  503ab7:	c1 e8 03             	shr    eax,0x3
  503aba:	a8 01                	test   al,0x1
  503abc:	75 20                	jne    0x503ade
  503abe:	8b 82 80 00 00 00    	mov    eax,DWORD PTR [edx+0x80]
  503ac4:	8d 8a 80 00 00 00    	lea    ecx,[edx+0x80]
  503aca:	3b c1                	cmp    eax,ecx
  503acc:	74 0c                	je     0x503ada
  503ace:	8b ff                	mov    edi,edi
  503ad0:	83 48 5c 01          	or     DWORD PTR [eax+0x5c],0x1
  503ad4:	8b 00                	mov    eax,DWORD PTR [eax]
  503ad6:	3b c1                	cmp    eax,ecx
  503ad8:	75 f6                	jne    0x503ad0
  503ada:	83 4a 18 08          	or     DWORD PTR [edx+0x18],0x8
  503ade:	c2 04 00             	ret    0x4
  503ae1:	cc                   	int3
  503ae2:	cc                   	int3
  503ae3:	cc                   	int3
  503ae4:	cc                   	int3
  503ae5:	cc                   	int3
  503ae6:	cc                   	int3
  503ae7:	cc                   	int3
  503ae8:	cc                   	int3
  503ae9:	cc                   	int3
  503aea:	cc                   	int3
  503aeb:	cc                   	int3
  503aec:	cc                   	int3
  503aed:	cc                   	int3
  503aee:	cc                   	int3
  503aef:	cc                   	int3
  503af0:	6a ff                	push   0xffffffff
  503af2:	68 48 de 86 00       	push   0x86de48
  503af7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  503afd:	50                   	push   eax
  503afe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  503b05:	51                   	push   ecx
  503b06:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  503b0a:	56                   	push   esi
  503b0b:	57                   	push   edi
  503b0c:	6a 00                	push   0x0
  503b0e:	6a 00                	push   0x0
  503b10:	8b f1                	mov    esi,ecx
  503b12:	50                   	push   eax
  503b13:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  503b17:	e8 34 9c ff ff       	call   0x4fd750
  503b1c:	33 c0                	xor    eax,eax
  503b1e:	b9 10 00 00 00       	mov    ecx,0x10
  503b23:	8d 7e 20             	lea    edi,[esi+0x20]
  503b26:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  503b28:	b9 10 00 00 00       	mov    ecx,0x10
  503b2d:	8d 7e 60             	lea    edi,[esi+0x60]
  503b30:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  503b32:	8b ce                	mov    ecx,esi
  503b34:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  503b3b:	00 
  503b3c:	e8 9f aa ff ff       	call   0x4fe5e0
  503b41:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  503b45:	5f                   	pop    edi
  503b46:	8b c6                	mov    eax,esi
  503b48:	5e                   	pop    esi
  503b49:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  503b50:	83 c4 10             	add    esp,0x10
  503b53:	c2 04 00             	ret    0x4
  503b56:	cc                   	int3
  503b57:	cc                   	int3
  503b58:	cc                   	int3
  503b59:	cc                   	int3
  503b5a:	cc                   	int3
  503b5b:	cc                   	int3
  503b5c:	cc                   	int3
  503b5d:	cc                   	int3
  503b5e:	cc                   	int3
  503b5f:	cc                   	int3
  503b60:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503b63:	8d 51 08             	lea    edx,[ecx+0x8]
  503b66:	53                   	push   ebx
  503b67:	32 db                	xor    bl,bl
  503b69:	3b c2                	cmp    eax,edx
  503b6b:	74 2e                	je     0x503b9b
  503b6d:	56                   	push   esi
  503b6e:	8b ff                	mov    edi,edi
  503b70:	8a 4c 24 0c          	mov    cl,BYTE PTR [esp+0xc]
  503b74:	84 c9                	test   cl,cl
  503b76:	75 18                	jne    0x503b90
  503b78:	8b 48 7c             	mov    ecx,DWORD PTR [eax+0x7c]
  503b7b:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  503b7e:	85 f6                	test   esi,esi
  503b80:	74 12                	je     0x503b94
  503b82:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  503b85:	80 b9 12 01 00 00 00 	cmp    BYTE PTR [ecx+0x112],0x0
  503b8c:	74 06                	je     0x503b94
  503b8e:	b3 01                	mov    bl,0x1
  503b90:	83 48 18 01          	or     DWORD PTR [eax+0x18],0x1
  503b94:	8b 00                	mov    eax,DWORD PTR [eax]
  503b96:	3b c2                	cmp    eax,edx
  503b98:	75 d6                	jne    0x503b70
  503b9a:	5e                   	pop    esi
  503b9b:	8a 44 24 08          	mov    al,BYTE PTR [esp+0x8]
  503b9f:	84 c0                	test   al,al
  503ba1:	75 0a                	jne    0x503bad
  503ba3:	84 db                	test   bl,bl
  503ba5:	75 06                	jne    0x503bad
  503ba7:	33 c0                	xor    eax,eax
  503ba9:	5b                   	pop    ebx
  503baa:	c2 04 00             	ret    0x4
  503bad:	b8 01 00 00 00       	mov    eax,0x1
  503bb2:	5b                   	pop    ebx
  503bb3:	c2 04 00             	ret    0x4
  503bb6:	cc                   	int3
  503bb7:	cc                   	int3
  503bb8:	cc                   	int3
  503bb9:	cc                   	int3
  503bba:	cc                   	int3
  503bbb:	cc                   	int3
  503bbc:	cc                   	int3
  503bbd:	cc                   	int3
  503bbe:	cc                   	int3
  503bbf:	cc                   	int3
  503bc0:	53                   	push   ebx
  503bc1:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  503bc5:	56                   	push   esi
  503bc6:	57                   	push   edi
  503bc7:	8b f1                	mov    esi,ecx
  503bc9:	8d 46 20             	lea    eax,[esi+0x20]
  503bcc:	53                   	push   ebx
  503bcd:	50                   	push   eax
  503bce:	e8 0d 14 f4 ff       	call   0x444fe0
  503bd3:	8d 7e 08             	lea    edi,[esi+0x8]
  503bd6:	8b 37                	mov    esi,DWORD PTR [edi]
  503bd8:	83 c4 08             	add    esp,0x8
  503bdb:	3b f7                	cmp    esi,edi
  503bdd:	74 14                	je     0x503bf3
  503bdf:	90                   	nop
  503be0:	8d 4e 20             	lea    ecx,[esi+0x20]
  503be3:	53                   	push   ebx
  503be4:	51                   	push   ecx
  503be5:	e8 f6 13 f4 ff       	call   0x444fe0
  503bea:	8b 36                	mov    esi,DWORD PTR [esi]
  503bec:	83 c4 08             	add    esp,0x8
  503bef:	3b f7                	cmp    esi,edi
  503bf1:	75 ed                	jne    0x503be0
  503bf3:	5f                   	pop    edi
  503bf4:	5e                   	pop    esi
  503bf5:	5b                   	pop    ebx
  503bf6:	c2 04 00             	ret    0x4
  503bf9:	cc                   	int3
  503bfa:	cc                   	int3
  503bfb:	cc                   	int3
  503bfc:	cc                   	int3
  503bfd:	cc                   	int3
  503bfe:	cc                   	int3
  503bff:	cc                   	int3
  503c00:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503c03:	8d 51 08             	lea    edx,[ecx+0x8]
  503c06:	3b c2                	cmp    eax,edx
  503c08:	74 20                	je     0x503c2a
  503c0a:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  503c0e:	56                   	push   esi
  503c0f:	90                   	nop
  503c10:	d9 41 04             	fld    DWORD PTR [ecx+0x4]
  503c13:	8b 31                	mov    esi,DWORD PTR [ecx]
  503c15:	d9 41 08             	fld    DWORD PTR [ecx+0x8]
  503c18:	89 70 60             	mov    DWORD PTR [eax+0x60],esi
  503c1b:	d9 c9                	fxch   st(1)
  503c1d:	d9 58 64             	fstp   DWORD PTR [eax+0x64]
  503c20:	d9 58 68             	fstp   DWORD PTR [eax+0x68]
  503c23:	8b 00                	mov    eax,DWORD PTR [eax]
  503c25:	3b c2                	cmp    eax,edx
  503c27:	75 e7                	jne    0x503c10
  503c29:	5e                   	pop    esi
  503c2a:	c2 04 00             	ret    0x4
  503c2d:	cc                   	int3
  503c2e:	cc                   	int3
  503c2f:	cc                   	int3
  503c30:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503c33:	8d 51 08             	lea    edx,[ecx+0x8]
  503c36:	3b c2                	cmp    eax,edx
  503c38:	74 10                	je     0x503c4a
  503c3a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  503c40:	83 48 18 10          	or     DWORD PTR [eax+0x18],0x10
  503c44:	8b 00                	mov    eax,DWORD PTR [eax]
  503c46:	3b c2                	cmp    eax,edx
  503c48:	75 f6                	jne    0x503c40
  503c4a:	83 49 18 10          	or     DWORD PTR [ecx+0x18],0x10
  503c4e:	c3                   	ret
  503c4f:	cc                   	int3
  503c50:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503c53:	8d 51 08             	lea    edx,[ecx+0x8]
  503c56:	3b c2                	cmp    eax,edx
  503c58:	74 10                	je     0x503c6a
  503c5a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  503c60:	83 60 18 ef          	and    DWORD PTR [eax+0x18],0xffffffef
  503c64:	8b 00                	mov    eax,DWORD PTR [eax]
  503c66:	3b c2                	cmp    eax,edx
  503c68:	75 f6                	jne    0x503c60
  503c6a:	83 61 18 ef          	and    DWORD PTR [ecx+0x18],0xffffffef
  503c6e:	c3                   	ret
  503c6f:	cc                   	int3
  503c70:	c3                   	ret
  503c71:	cc                   	int3
  503c72:	cc                   	int3
  503c73:	cc                   	int3
  503c74:	cc                   	int3
  503c75:	cc                   	int3
  503c76:	cc                   	int3
  503c77:	cc                   	int3
  503c78:	cc                   	int3
  503c79:	cc                   	int3
  503c7a:	cc                   	int3
  503c7b:	cc                   	int3
  503c7c:	cc                   	int3
  503c7d:	cc                   	int3
  503c7e:	cc                   	int3
  503c7f:	cc                   	int3
  503c80:	53                   	push   ebx
  503c81:	56                   	push   esi
  503c82:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  503c86:	57                   	push   edi
  503c87:	8b f9                	mov    edi,ecx
  503c89:	8d 9f 78 03 00 00    	lea    ebx,[edi+0x378]
  503c8f:	56                   	push   esi
  503c90:	8b cb                	mov    ecx,ebx
  503c92:	e8 09 97 f5 ff       	call   0x45d3a0
  503c97:	85 c0                	test   eax,eax
  503c99:	75 24                	jne    0x503cbf
  503c9b:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  503c9e:	89 30                	mov    DWORD PTR [eax],esi
  503ca0:	89 73 04             	mov    DWORD PTR [ebx+0x4],esi
  503ca3:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  503ca6:	89 1e                	mov    DWORD PTR [esi],ebx
  503ca8:	ff 87 90 03 00 00    	inc    DWORD PTR [edi+0x390]
  503cae:	8b 46 70             	mov    eax,DWORD PTR [esi+0x70]
  503cb1:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  503cb4:	e8 87 ec f4 ff       	call   0x452940
  503cb9:	01 87 94 03 00 00    	add    DWORD PTR [edi+0x394],eax
  503cbf:	5f                   	pop    edi
  503cc0:	5e                   	pop    esi
  503cc1:	5b                   	pop    ebx
  503cc2:	c2 04 00             	ret    0x4
  503cc5:	cc                   	int3
  503cc6:	cc                   	int3
  503cc7:	cc                   	int3
  503cc8:	cc                   	int3
  503cc9:	cc                   	int3
  503cca:	cc                   	int3
  503ccb:	cc                   	int3
  503ccc:	cc                   	int3
  503ccd:	cc                   	int3
  503cce:	cc                   	int3
  503ccf:	cc                   	int3
  503cd0:	56                   	push   esi
  503cd1:	57                   	push   edi
  503cd2:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  503cd6:	8b f1                	mov    esi,ecx
  503cd8:	57                   	push   edi
  503cd9:	8d 8e 78 03 00 00    	lea    ecx,[esi+0x378]
  503cdf:	e8 bc 96 f5 ff       	call   0x45d3a0
  503ce4:	85 c0                	test   eax,eax
  503ce6:	74 10                	je     0x503cf8
  503ce8:	ff 8e 90 03 00 00    	dec    DWORD PTR [esi+0x390]
  503cee:	8b 07                	mov    eax,DWORD PTR [edi]
  503cf0:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  503cf3:	89 01                	mov    DWORD PTR [ecx],eax
  503cf5:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  503cf8:	5f                   	pop    edi
  503cf9:	5e                   	pop    esi
  503cfa:	c2 04 00             	ret    0x4
  503cfd:	cc                   	int3
  503cfe:	cc                   	int3
  503cff:	cc                   	int3
  503d00:	55                   	push   ebp
  503d01:	8b ec                	mov    ebp,esp
  503d03:	83 e4 f0             	and    esp,0xfffffff0
  503d06:	81 ec d4 00 00 00    	sub    esp,0xd4
  503d0c:	a0 ec 86 8f 00       	mov    al,ds:0x8f86ec
  503d11:	84 c0                	test   al,al
  503d13:	53                   	push   ebx
  503d14:	56                   	push   esi
  503d15:	8b d9                	mov    ebx,ecx
  503d17:	57                   	push   edi
  503d18:	89 5c 24 4c          	mov    DWORD PTR [esp+0x4c],ebx
  503d1c:	0f 84 a2 02 00 00    	je     0x503fc4
  503d22:	83 3b 00             	cmp    DWORD PTR [ebx],0x0
  503d25:	0f 8e 99 02 00 00    	jle    0x503fc4
  503d2b:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  503d2e:	8b 08                	mov    ecx,DWORD PTR [eax]
  503d30:	51                   	push   ecx
  503d31:	8d 94 24 a4 00 00 00 	lea    edx,[esp+0xa4]
  503d38:	52                   	push   edx
  503d39:	c7 44 24 20 00 00 00 	mov    DWORD PTR [esp+0x20],0x0
  503d40:	00 
  503d41:	e8 9a 12 f4 ff       	call   0x444fe0
  503d46:	8b 8b 78 03 00 00    	mov    ecx,DWORD PTR [ebx+0x378]
  503d4c:	8d 83 78 03 00 00    	lea    eax,[ebx+0x378]
  503d52:	83 c4 08             	add    esp,0x8
  503d55:	3b c8                	cmp    ecx,eax
  503d57:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  503d5b:	0f 84 35 02 00 00    	je     0x503f96
  503d61:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  503d65:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  503d68:	8d 41 08             	lea    eax,[ecx+0x8]
  503d6b:	3b f8                	cmp    edi,eax
  503d6d:	0f 84 0f 02 00 00    	je     0x503f82
  503d73:	eb 0b                	jmp    0x503d80
  503d75:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  503d7c:	8d 64 24 00          	lea    esp,[esp+0x0]
  503d80:	8b 87 80 00 00 00    	mov    eax,DWORD PTR [edi+0x80]
  503d86:	8d b7 80 00 00 00    	lea    esi,[edi+0x80]
  503d8c:	3b c6                	cmp    eax,esi
  503d8e:	0f 84 dd 01 00 00    	je     0x503f71
  503d94:	8b 47 7c             	mov    eax,DWORD PTR [edi+0x7c]
  503d97:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  503d9a:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  503d9e:	8b 81 98 00 00 00    	mov    eax,DWORD PTR [ecx+0x98]
  503da4:	6a 00                	push   0x0
  503da6:	42                   	inc    edx
  503da7:	6a 01                	push   0x1
  503da9:	50                   	push   eax
  503daa:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  503dae:	e8 4d f6 ff ff       	call   0x503400
  503db3:	83 c4 0c             	add    esp,0xc
  503db6:	85 c0                	test   eax,eax
  503db8:	89 83 8c 03 00 00    	mov    DWORD PTR [ebx+0x38c],eax
  503dbe:	0f 84 ad 01 00 00    	je     0x503f71
  503dc4:	8d 94 24 94 00 00 00 	lea    edx,[esp+0x94]
  503dcb:	52                   	push   edx
  503dcc:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  503dcf:	8d 44 24 68          	lea    eax,[esp+0x68]
  503dd3:	50                   	push   eax
  503dd4:	8d 4c 24 78          	lea    ecx,[esp+0x78]
  503dd8:	51                   	push   ecx
  503dd9:	52                   	push   edx
  503dda:	c7 44 24 24 00 00 00 	mov    DWORD PTR [esp+0x24],0x0
  503de1:	00 
  503de2:	e8 19 8e 1b 00       	call   0x6bcc00
  503de7:	0f b7 47 1c          	movzx  eax,WORD PTR [edi+0x1c]
  503deb:	8b 8b 8c 03 00 00    	mov    ecx,DWORD PTR [ebx+0x38c]
  503df1:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  503df4:	50                   	push   eax
  503df5:	51                   	push   ecx
  503df6:	52                   	push   edx
  503df7:	e8 e4 b0 1c 00       	call   0x6ceee0
  503dfc:	83 c4 1c             	add    esp,0x1c
  503dff:	84 c0                	test   al,al
  503e01:	0f 84 65 01 00 00    	je     0x503f6c
  503e07:	8b 36                	mov    esi,DWORD PTR [esi]
  503e09:	8d 87 80 00 00 00    	lea    eax,[edi+0x80]
  503e0f:	3b f0                	cmp    esi,eax
  503e11:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  503e18:	00 
  503e19:	0f 84 4d 01 00 00    	je     0x503f6c
  503e1f:	90                   	nop
  503e20:	8b 47 7c             	mov    eax,DWORD PTR [edi+0x7c]
  503e23:	3b 44 24 1c          	cmp    eax,DWORD PTR [esp+0x1c]
  503e27:	74 04                	je     0x503e2d
  503e29:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  503e2d:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  503e30:	05 c8 00 00 00       	add    eax,0xc8
  503e35:	8b 00                	mov    eax,DWORD PTR [eax]
  503e37:	85 c0                	test   eax,eax
  503e39:	0f 95 c3             	setne  bl
  503e3c:	84 db                	test   bl,bl
  503e3e:	0f 84 b1 00 00 00    	je     0x503ef5
  503e44:	8d 8c 24 a0 00 00 00 	lea    ecx,[esp+0xa0]
  503e4b:	51                   	push   ecx
  503e4c:	8d 56 6a             	lea    edx,[esi+0x6a]
  503e4f:	52                   	push   edx
  503e50:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  503e54:	51                   	push   ecx
  503e55:	8d 54 24 3c          	lea    edx,[esp+0x3c]
  503e59:	52                   	push   edx
  503e5a:	50                   	push   eax
  503e5b:	e8 80 a1 ff ff       	call   0x4fdfe0
  503e60:	8b 46 50             	mov    eax,DWORD PTR [esi+0x50]
  503e63:	8b 4e 54             	mov    ecx,DWORD PTR [esi+0x54]
  503e66:	8b 56 58             	mov    edx,DWORD PTR [esi+0x58]
  503e69:	89 44 24 64          	mov    DWORD PTR [esp+0x64],eax
  503e6d:	8d 44 24 64          	lea    eax,[esp+0x64]
  503e71:	89 4c 24 68          	mov    DWORD PTR [esp+0x68],ecx
  503e75:	50                   	push   eax
  503e76:	8d 8c 24 b8 00 00 00 	lea    ecx,[esp+0xb8]
  503e7d:	89 54 24 70          	mov    DWORD PTR [esp+0x70],edx
  503e81:	51                   	push   ecx
  503e82:	8b d0                	mov    edx,eax
  503e84:	52                   	push   edx
  503e85:	c7 44 24 7c 00 00 80 	mov    DWORD PTR [esp+0x7c],0x3f800000
  503e8c:	3f 
  503e8d:	e8 8e 9a 1b 00       	call   0x6bd920
  503e92:	d9 46 0c             	fld    DWORD PTR [esi+0xc]
  503e95:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  503e99:	8b 44 24 34          	mov    eax,DWORD PTR [esp+0x34]
  503e9d:	d8 c9                	fmul   st,st(1)
  503e9f:	83 c4 20             	add    esp,0x20
  503ea2:	83 c8 02             	or     eax,0x2
  503ea5:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  503ea9:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  503ead:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  503eb1:	d8 c9                	fmul   st,st(1)
  503eb3:	d9 5c 24 34          	fstp   DWORD PTR [esp+0x34]
  503eb7:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  503ebb:	d8 c9                	fmul   st,st(1)
  503ebd:	d9 5c 24 38          	fstp   DWORD PTR [esp+0x38]
  503ec1:	d9 44 24 3c          	fld    DWORD PTR [esp+0x3c]
  503ec5:	d8 c9                	fmul   st,st(1)
  503ec7:	d9 5c 24 3c          	fstp   DWORD PTR [esp+0x3c]
  503ecb:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  503ecf:	d8 c9                	fmul   st,st(1)
  503ed1:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  503ed5:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  503ed9:	d8 c9                	fmul   st,st(1)
  503edb:	d9 5c 24 24          	fstp   DWORD PTR [esp+0x24]
  503edf:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  503ee3:	d8 c9                	fmul   st,st(1)
  503ee5:	d9 5c 24 28          	fstp   DWORD PTR [esp+0x28]
  503ee9:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  503eed:	d8 c9                	fmul   st,st(1)
  503eef:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  503ef3:	dd d8                	fstp   st(0)
  503ef5:	8d 44 24 7c          	lea    eax,[esp+0x7c]
  503ef9:	50                   	push   eax
  503efa:	8d 8c 24 8c 00 00 00 	lea    ecx,[esp+0x8c]
  503f01:	51                   	push   ecx
  503f02:	8d 94 24 9c 00 00 00 	lea    edx,[esp+0x9c]
  503f09:	52                   	push   edx
  503f0a:	8d 44 24 70          	lea    eax,[esp+0x70]
  503f0e:	50                   	push   eax
  503f0f:	8d 8c 24 80 00 00 00 	lea    ecx,[esp+0x80]
  503f16:	51                   	push   ecx
  503f17:	56                   	push   esi
  503f18:	e8 33 b0 ff ff       	call   0x4fef50
  503f1d:	83 c4 18             	add    esp,0x18
  503f20:	8a d3                	mov    dl,bl
  503f22:	f6 da                	neg    dl
  503f24:	8d 44 24 20          	lea    eax,[esp+0x20]
  503f28:	8d 4c 24 30          	lea    ecx,[esp+0x30]
  503f2c:	1b d2                	sbb    edx,edx
  503f2e:	23 d0                	and    edx,eax
  503f30:	f6 db                	neg    bl
  503f32:	52                   	push   edx
  503f33:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  503f37:	8d 84 24 8c 00 00 00 	lea    eax,[esp+0x8c]
  503f3e:	1b db                	sbb    ebx,ebx
  503f40:	23 d9                	and    ebx,ecx
  503f42:	53                   	push   ebx
  503f43:	52                   	push   edx
  503f44:	50                   	push   eax
  503f45:	8d 8c 24 8c 00 00 00 	lea    ecx,[esp+0x8c]
  503f4c:	51                   	push   ecx
  503f4d:	56                   	push   esi
  503f4e:	b9 cc 77 98 00       	mov    ecx,0x9877cc
  503f53:	e8 08 d2 1b 00       	call   0x6c1160
  503f58:	8b 36                	mov    esi,DWORD PTR [esi]
  503f5a:	8d 87 80 00 00 00    	lea    eax,[edi+0x80]
  503f60:	3b f0                	cmp    esi,eax
  503f62:	0f 85 b8 fe ff ff    	jne    0x503e20
  503f68:	8b 5c 24 4c          	mov    ebx,DWORD PTR [esp+0x4c]
  503f6c:	e8 7f 63 1d 00       	call   0x6da2f0
  503f71:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  503f75:	8b 3f                	mov    edi,DWORD PTR [edi]
  503f77:	8d 41 08             	lea    eax,[ecx+0x8]
  503f7a:	3b f8                	cmp    edi,eax
  503f7c:	0f 85 fe fd ff ff    	jne    0x503d80
  503f82:	8b 01                	mov    eax,DWORD PTR [ecx]
  503f84:	8d 8b 78 03 00 00    	lea    ecx,[ebx+0x378]
  503f8a:	3b c1                	cmp    eax,ecx
  503f8c:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  503f90:	0f 85 cb fd ff ff    	jne    0x503d61
  503f96:	8b 15 50 6a 91 00    	mov    edx,DWORD PTR ds:0x916a50
  503f9c:	a1 54 6a 91 00       	mov    eax,ds:0x916a54
  503fa1:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  503fa5:	68 c8 00 00 00       	push   0xc8
  503faa:	52                   	push   edx
  503fab:	8b 13                	mov    edx,DWORD PTR [ebx]
  503fad:	68 f4 01 00 00       	push   0x1f4
  503fb2:	50                   	push   eax
  503fb3:	6a 2e                	push   0x2e
  503fb5:	51                   	push   ecx
  503fb6:	68 00 04 00 00       	push   0x400
  503fbb:	52                   	push   edx
  503fbc:	e8 af 27 1c 00       	call   0x6c6770
  503fc1:	83 c4 20             	add    esp,0x20
  503fc4:	5f                   	pop    edi
  503fc5:	5e                   	pop    esi
  503fc6:	5b                   	pop    ebx
  503fc7:	8b e5                	mov    esp,ebp
  503fc9:	5d                   	pop    ebp
  503fca:	c2 04 00             	ret    0x4
  503fcd:	cc                   	int3
  503fce:	cc                   	int3
  503fcf:	cc                   	int3
  503fd0:	56                   	push   esi
  503fd1:	8b f1                	mov    esi,ecx
  503fd3:	e8 58 b1 ff ff       	call   0x4ff130
  503fd8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  503fdd:	74 16                	je     0x503ff5
  503fdf:	85 f6                	test   esi,esi
  503fe1:	74 12                	je     0x503ff5
  503fe3:	6a 00                	push   0x0
  503fe5:	68 a0 00 00 00       	push   0xa0
  503fea:	56                   	push   esi
  503feb:	b9 30 5b 92 00       	mov    ecx,0x925b30
  503ff0:	e8 7b c3 0c 00       	call   0x5d0370
  503ff5:	8b c6                	mov    eax,esi
  503ff7:	5e                   	pop    esi
  503ff8:	c2 04 00             	ret    0x4
  503ffb:	cc                   	int3
  503ffc:	cc                   	int3
  503ffd:	cc                   	int3
  503ffe:	cc                   	int3
  503fff:	cc                   	int3
  504000:	55                   	push   ebp
  504001:	8b ec                	mov    ebp,esp
  504003:	83 e4 f0             	and    esp,0xfffffff0
  504006:	83 ec 34             	sub    esp,0x34
  504009:	53                   	push   ebx
  50400a:	56                   	push   esi
  50400b:	57                   	push   edi
  50400c:	8b f9                	mov    edi,ecx
  50400e:	e8 1d b5 1b 00       	call   0x6bf530
  504013:	33 db                	xor    ebx,ebx
  504015:	83 f8 03             	cmp    eax,0x3
  504018:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  50401b:	0f 94 c3             	sete   bl
  50401e:	33 f6                	xor    esi,esi
  504020:	43                   	inc    ebx
  504021:	3b c6                	cmp    eax,esi
  504023:	89 5c 24 1c          	mov    DWORD PTR [esp+0x1c],ebx
  504027:	75 38                	jne    0x504061
  504029:	3b de                	cmp    ebx,esi
  50402b:	7e 29                	jle    0x504056
  50402d:	81 c7 20 03 00 00    	add    edi,0x320
  504033:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  504036:	57                   	push   edi
  504037:	50                   	push   eax
  504038:	e8 03 b3 f5 ff       	call   0x45f340
  50403d:	d8 5d 0c             	fcomp  DWORD PTR [ebp+0xc]
  504040:	83 c4 08             	add    esp,0x8
  504043:	df e0                	fnstsw ax
  504045:	f6 c4 05             	test   ah,0x5
  504048:	0f 8b 93 00 00 00    	jnp    0x5040e1
  50404e:	46                   	inc    esi
  50404f:	83 c7 10             	add    edi,0x10
  504052:	3b f3                	cmp    esi,ebx
  504054:	7c dd                	jl     0x504033
  504056:	32 c0                	xor    al,al
  504058:	5f                   	pop    edi
  504059:	5e                   	pop    esi
  50405a:	5b                   	pop    ebx
  50405b:	8b e5                	mov    esp,ebp
  50405d:	5d                   	pop    ebp
  50405e:	c2 10 00             	ret    0x10
  504061:	3b de                	cmp    ebx,esi
  504063:	89 74 24 18          	mov    DWORD PTR [esp+0x18],esi
  504067:	7e ed                	jle    0x504056
  504069:	8d b7 28 03 00 00    	lea    esi,[edi+0x328]
  50406f:	8b 7d 08             	mov    edi,DWORD PTR [ebp+0x8]
  504072:	8d 5e f8             	lea    ebx,[esi-0x8]
  504075:	53                   	push   ebx
  504076:	57                   	push   edi
  504077:	e8 c4 b2 f5 ff       	call   0x45f340
  50407c:	d8 55 0c             	fcom   DWORD PTR [ebp+0xc]
  50407f:	83 c4 08             	add    esp,0x8
  504082:	df e0                	fnstsw ax
  504084:	f6 c4 05             	test   ah,0x5
  504087:	7a 63                	jp     0x5040ec
  504089:	d9 07                	fld    DWORD PTR [edi]
  50408b:	d8 23                	fsub   DWORD PTR [ebx]
  50408d:	d9 47 04             	fld    DWORD PTR [edi+0x4]
  504090:	d8 66 fc             	fsub   DWORD PTR [esi-0x4]
  504093:	d9 47 08             	fld    DWORD PTR [edi+0x8]
  504096:	d8 26                	fsub   DWORD PTR [esi]
  504098:	d9 5c 24 28          	fstp   DWORD PTR [esp+0x28]
  50409c:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  5040a2:	d8 f3                	fdiv   st,st(3)
  5040a4:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  5040a8:	d9 c9                	fxch   st(1)
  5040aa:	d8 4c 24 14          	fmul   DWORD PTR [esp+0x14]
  5040ae:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  5040b2:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  5040b6:	d8 c9                	fmul   st,st(1)
  5040b8:	dd da                	fstp   st(2)
  5040ba:	dd d8                	fstp   st(0)
  5040bc:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  5040c0:	d8 4c 24 14          	fmul   DWORD PTR [esp+0x14]
  5040c4:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  5040c8:	d8 4e 18             	fmul   DWORD PTR [esi+0x18]
  5040cb:	d9 ca                	fxch   st(2)
  5040cd:	d8 4e 1c             	fmul   DWORD PTR [esi+0x1c]
  5040d0:	de c2                	faddp  st(2),st
  5040d2:	d8 4e 20             	fmul   DWORD PTR [esi+0x20]
  5040d5:	de c1                	faddp  st(1),st
  5040d7:	d8 5d 14             	fcomp  DWORD PTR [ebp+0x14]
  5040da:	df e0                	fnstsw ax
  5040dc:	f6 c4 41             	test   ah,0x41
  5040df:	75 0d                	jne    0x5040ee
  5040e1:	b0 01                	mov    al,0x1
  5040e3:	5f                   	pop    edi
  5040e4:	5e                   	pop    esi
  5040e5:	5b                   	pop    ebx
  5040e6:	8b e5                	mov    esp,ebp
  5040e8:	5d                   	pop    ebp
  5040e9:	c2 10 00             	ret    0x10
  5040ec:	dd d8                	fstp   st(0)
  5040ee:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  5040f2:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  5040f6:	40                   	inc    eax
  5040f7:	83 c6 10             	add    esi,0x10
  5040fa:	3b c1                	cmp    eax,ecx
  5040fc:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  504100:	0f 8c 6c ff ff ff    	jl     0x504072
  504106:	5f                   	pop    edi
  504107:	5e                   	pop    esi
  504108:	32 c0                	xor    al,al
  50410a:	5b                   	pop    ebx
  50410b:	8b e5                	mov    esp,ebp
  50410d:	5d                   	pop    ebp
  50410e:	c2 10 00             	ret    0x10
  504111:	cc                   	int3
  504112:	cc                   	int3
  504113:	cc                   	int3
  504114:	cc                   	int3
  504115:	cc                   	int3
  504116:	cc                   	int3
  504117:	cc                   	int3
  504118:	cc                   	int3
  504119:	cc                   	int3
  50411a:	cc                   	int3
  50411b:	cc                   	int3
  50411c:	cc                   	int3
  50411d:	cc                   	int3
  50411e:	cc                   	int3
  50411f:	cc                   	int3
  504120:	55                   	push   ebp
  504121:	8b ec                	mov    ebp,esp
  504123:	83 e4 f0             	and    esp,0xfffffff0
  504126:	83 ec 10             	sub    esp,0x10
  504129:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  50412c:	8b 10                	mov    edx,DWORD PTR [eax]
  50412e:	89 14 24             	mov    DWORD PTR [esp],edx
  504131:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  504134:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  504137:	89 54 24 04          	mov    DWORD PTR [esp+0x4],edx
  50413b:	8b 55 14             	mov    edx,DWORD PTR [ebp+0x14]
  50413e:	52                   	push   edx
  50413f:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  504142:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  504146:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  504149:	50                   	push   eax
  50414a:	52                   	push   edx
  50414b:	8d 44 24 0c          	lea    eax,[esp+0xc]
  50414f:	50                   	push   eax
  504150:	e8 ab fe ff ff       	call   0x504000
  504155:	8b e5                	mov    esp,ebp
  504157:	5d                   	pop    ebp
  504158:	c2 10 00             	ret    0x10
  50415b:	cc                   	int3
  50415c:	cc                   	int3
  50415d:	cc                   	int3
  50415e:	cc                   	int3
  50415f:	cc                   	int3
  504160:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  504164:	f7 40 18 00 00 02 00 	test   DWORD PTR [eax+0x18],0x20000
  50416b:	74 05                	je     0x504172
  50416d:	b0 01                	mov    al,0x1
  50416f:	c2 0c 00             	ret    0xc
  504172:	8b 50 64             	mov    edx,DWORD PTR [eax+0x64]
  504175:	89 54 24 04          	mov    DWORD PTR [esp+0x4],edx
  504179:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  50417d:	52                   	push   edx
  50417e:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  504182:	52                   	push   edx
  504183:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  504187:	52                   	push   edx
  504188:	83 c0 50             	add    eax,0x50
  50418b:	50                   	push   eax
  50418c:	e8 6f fe ff ff       	call   0x504000
  504191:	c2 0c 00             	ret    0xc
  504194:	cc                   	int3
  504195:	cc                   	int3
  504196:	cc                   	int3
  504197:	cc                   	int3
  504198:	cc                   	int3
  504199:	cc                   	int3
  50419a:	cc                   	int3
  50419b:	cc                   	int3
  50419c:	cc                   	int3
  50419d:	cc                   	int3
  50419e:	cc                   	int3
  50419f:	cc                   	int3
  5041a0:	51                   	push   ecx
  5041a1:	db 05 e8 5a 92 00    	fild   DWORD PTR ds:0x925ae8
  5041a7:	8b 0d 40 6a 91 00    	mov    ecx,DWORD PTR ds:0x916a40
  5041ad:	81 f9 40 6a 91 00    	cmp    ecx,0x916a40
  5041b3:	d8 0d 84 09 89 00    	fmul   DWORD PTR ds:0x890984
  5041b9:	d9 1c 24             	fstp   DWORD PTR [esp]
  5041bc:	74 44                	je     0x504202
  5041be:	b2 03                	mov    dl,0x3
  5041c0:	56                   	push   esi
  5041c1:	8a 41 26             	mov    al,BYTE PTR [ecx+0x26]
  5041c4:	3c 02                	cmp    al,0x2
  5041c6:	75 16                	jne    0x5041de
  5041c8:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  5041cb:	8b 70 0c             	mov    esi,DWORD PTR [eax+0xc]
  5041ce:	85 f6                	test   esi,esi
  5041d0:	75 25                	jne    0x5041f7
  5041d2:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5041d6:	88 51 26             	mov    BYTE PTR [ecx+0x26],dl
  5041d9:	89 41 28             	mov    DWORD PTR [ecx+0x28],eax
  5041dc:	eb 19                	jmp    0x5041f7
  5041de:	3a c2                	cmp    al,dl
  5041e0:	75 15                	jne    0x5041f7
  5041e2:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  5041e6:	d8 61 28             	fsub   DWORD PTR [ecx+0x28]
  5041e9:	d8 59 20             	fcomp  DWORD PTR [ecx+0x20]
  5041ec:	df e0                	fnstsw ax
  5041ee:	f6 c4 41             	test   ah,0x41
  5041f1:	75 04                	jne    0x5041f7
  5041f3:	c6 41 26 01          	mov    BYTE PTR [ecx+0x26],0x1
  5041f7:	8b 09                	mov    ecx,DWORD PTR [ecx]
  5041f9:	81 f9 40 6a 91 00    	cmp    ecx,0x916a40
  5041ff:	75 c0                	jne    0x5041c1
  504201:	5e                   	pop    esi
  504202:	59                   	pop    ecx
  504203:	c3                   	ret
  504204:	cc                   	int3
  504205:	cc                   	int3
  504206:	cc                   	int3
  504207:	cc                   	int3
  504208:	cc                   	int3
  504209:	cc                   	int3
  50420a:	cc                   	int3
  50420b:	cc                   	int3
  50420c:	cc                   	int3
  50420d:	cc                   	int3
  50420e:	cc                   	int3
  50420f:	cc                   	int3
  504210:	55                   	push   ebp
  504211:	56                   	push   esi
  504212:	8b 35 40 6a 91 00    	mov    esi,DWORD PTR ds:0x916a40
  504218:	33 ed                	xor    ebp,ebp
  50421a:	81 fe 40 6a 91 00    	cmp    esi,0x916a40
  504220:	0f 84 b7 00 00 00    	je     0x5042dd
  504226:	53                   	push   ebx
  504227:	57                   	push   edi
  504228:	8a 46 26             	mov    al,BYTE PTR [esi+0x26]
  50422b:	8b 7e 08             	mov    edi,DWORD PTR [esi+0x8]
  50422e:	32 db                	xor    bl,bl
  504230:	3c 01                	cmp    al,0x1
  504232:	0f 85 95 00 00 00    	jne    0x5042cd
  504238:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50423c:	d9 00                	fld    DWORD PTR [eax]
  50423e:	d8 66 10             	fsub   DWORD PTR [esi+0x10]
  504241:	d9 e1                	fabs
  504243:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  504246:	d8 66 14             	fsub   DWORD PTR [esi+0x14]
  504249:	d9 e1                	fabs
  50424b:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  50424e:	d8 66 18             	fsub   DWORD PTR [esi+0x18]
  504251:	d9 e1                	fabs
  504253:	d9 46 0c             	fld    DWORD PTR [esi+0xc]
  504256:	d9 c1                	fld    st(1)
  504258:	d8 ca                	fmul   st,st(2)
  50425a:	d9 c3                	fld    st(3)
  50425c:	d8 cc                	fmul   st,st(4)
  50425e:	de c1                	faddp  st(1),st
  504260:	d9 c4                	fld    st(4)
  504262:	d8 cd                	fmul   st,st(5)
  504264:	de c1                	faddp  st(1),st
  504266:	d9 c1                	fld    st(1)
  504268:	d8 ca                	fmul   st,st(2)
  50426a:	de d9                	fcompp
  50426c:	dd d8                	fstp   st(0)
  50426e:	dd d8                	fstp   st(0)
  504270:	df e0                	fnstsw ax
  504272:	8a 46 27             	mov    al,BYTE PTR [esi+0x27]
  504275:	dd d8                	fstp   st(0)
  504277:	f6 c4 41             	test   ah,0x41
  50427a:	dd d8                	fstp   st(0)
  50427c:	75 6b                	jne    0x5042e9
  50427e:	a8 01                	test   al,0x1
  504280:	75 4b                	jne    0x5042cd
  504282:	66 8b 46 24          	mov    ax,WORD PTR [esi+0x24]
  504286:	66 85 c0             	test   ax,ax
  504289:	74 2e                	je     0x5042b9
  50428b:	66 3d ff ff          	cmp    ax,0xffff
  50428f:	74 22                	je     0x5042b3
  504291:	68 18 32 8f 00       	push   0x8f3218
  504296:	68 ff ff 00 00       	push   0xffff
  50429b:	e8 00 97 f5 ff       	call   0x45d9a0
  5042a0:	0f b7 4e 24          	movzx  ecx,WORD PTR [esi+0x24]
  5042a4:	83 c4 08             	add    esp,0x8
  5042a7:	3b c1                	cmp    eax,ecx
  5042a9:	8a 46 27             	mov    al,BYTE PTR [esi+0x27]
  5042ac:	76 34                	jbe    0x5042e2
  5042ae:	0c 02                	or     al,0x2
  5042b0:	88 46 27             	mov    BYTE PTR [esi+0x27],al
  5042b3:	b3 01                	mov    bl,0x1
  5042b5:	c6 46 26 02          	mov    BYTE PTR [esi+0x26],0x2
  5042b9:	8a 46 27             	mov    al,BYTE PTR [esi+0x27]
  5042bc:	0c 01                	or     al,0x1
  5042be:	84 db                	test   bl,bl
  5042c0:	88 46 27             	mov    BYTE PTR [esi+0x27],al
  5042c3:	74 08                	je     0x5042cd
  5042c5:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  5042c9:	89 3c aa             	mov    DWORD PTR [edx+ebp*4],edi
  5042cc:	45                   	inc    ebp
  5042cd:	8b 36                	mov    esi,DWORD PTR [esi]
  5042cf:	81 fe 40 6a 91 00    	cmp    esi,0x916a40
  5042d5:	0f 85 4d ff ff ff    	jne    0x504228
  5042db:	5f                   	pop    edi
  5042dc:	5b                   	pop    ebx
  5042dd:	5e                   	pop    esi
  5042de:	8b c5                	mov    eax,ebp
  5042e0:	5d                   	pop    ebp
  5042e1:	c3                   	ret
  5042e2:	24 fd                	and    al,0xfd
  5042e4:	88 46 27             	mov    BYTE PTR [esi+0x27],al
  5042e7:	eb d0                	jmp    0x5042b9
  5042e9:	24 fc                	and    al,0xfc
  5042eb:	88 46 27             	mov    BYTE PTR [esi+0x27],al
  5042ee:	eb dd                	jmp    0x5042cd
  5042f0:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5042f4:	81 39 00 bd 03 00    	cmp    DWORD PTR [ecx],0x3bd00
  5042fa:	75 2a                	jne    0x504326
  5042fc:	8d 41 17             	lea    eax,[ecx+0x17]
  5042ff:	8b d0                	mov    edx,eax
  504301:	56                   	push   esi
  504302:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  504305:	83 e2 f0             	and    edx,0xfffffff0
  504308:	2b f2                	sub    esi,edx
  50430a:	8d 4c 0e 08          	lea    ecx,[esi+ecx*1+0x8]
  50430e:	c1 e9 05             	shr    ecx,0x5
  504311:	83 e0 f0             	and    eax,0xfffffff0
  504314:	a3 58 60 91 00       	mov    ds:0x916058,eax
  504319:	89 0d 5c 60 91 00    	mov    DWORD PTR ds:0x91605c,ecx
  50431f:	b8 01 00 00 00       	mov    eax,0x1
  504324:	5e                   	pop    esi
  504325:	c3                   	ret
  504326:	33 c0                	xor    eax,eax
  504328:	c3                   	ret
  504329:	cc                   	int3
  50432a:	cc                   	int3
  50432b:	cc                   	int3
  50432c:	cc                   	int3
  50432d:	cc                   	int3
  50432e:	cc                   	int3
  50432f:	cc                   	int3
  504330:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  504334:	8b 08                	mov    ecx,DWORD PTR [eax]
  504336:	33 c0                	xor    eax,eax
  504338:	81 f9 00 bd 03 00    	cmp    ecx,0x3bd00
  50433e:	75 0f                	jne    0x50434f
  504340:	a3 5c 60 91 00       	mov    ds:0x91605c,eax
  504345:	a3 58 60 91 00       	mov    ds:0x916058,eax
  50434a:	b8 01 00 00 00       	mov    eax,0x1
  50434f:	c3                   	ret
  504350:	56                   	push   esi
  504351:	8b f1                	mov    esi,ecx
  504353:	8b 06                	mov    eax,DWORD PTR [esi]
  504355:	3b c6                	cmp    eax,esi
  504357:	74 25                	je     0x50437e
  504359:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  504360:	8b 08                	mov    ecx,DWORD PTR [eax]
  504362:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  504365:	89 0a                	mov    DWORD PTR [edx],ecx
  504367:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50436a:	8d 48 fc             	lea    ecx,[eax-0x4]
  50436d:	85 c9                	test   ecx,ecx
  50436f:	74 07                	je     0x504378
  504371:	8b 01                	mov    eax,DWORD PTR [ecx]
  504373:	6a 01                	push   0x1
  504375:	ff 50 04             	call   DWORD PTR [eax+0x4]
  504378:	8b 06                	mov    eax,DWORD PTR [esi]
  50437a:	3b c6                	cmp    eax,esi
  50437c:	75 e2                	jne    0x504360
  50437e:	5e                   	pop    esi
  50437f:	c3                   	ret
  504380:	56                   	push   esi
  504381:	8b f1                	mov    esi,ecx
  504383:	e8 88 20 f6 ff       	call   0x466410
  504388:	85 c0                	test   eax,eax
  50438a:	74 17                	je     0x5043a3
  50438c:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  504390:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  504393:	8b 0e                	mov    ecx,DWORD PTR [esi]
  504395:	89 06                	mov    DWORD PTR [esi],eax
  504397:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50439a:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50439d:	89 08                	mov    DWORD PTR [eax],ecx
  50439f:	5e                   	pop    esi
  5043a0:	c2 04 00             	ret    0x4
  5043a3:	8b 0e                	mov    ecx,DWORD PTR [esi]
  5043a5:	33 c0                	xor    eax,eax
  5043a7:	89 06                	mov    DWORD PTR [esi],eax
  5043a9:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5043ac:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5043af:	89 08                	mov    DWORD PTR [eax],ecx
  5043b1:	5e                   	pop    esi
  5043b2:	c2 04 00             	ret    0x4
  5043b5:	cc                   	int3
  5043b6:	cc                   	int3
  5043b7:	cc                   	int3
  5043b8:	cc                   	int3
  5043b9:	cc                   	int3
  5043ba:	cc                   	int3
  5043bb:	cc                   	int3
  5043bc:	cc                   	int3
  5043bd:	cc                   	int3
  5043be:	cc                   	int3
  5043bf:	cc                   	int3
  5043c0:	56                   	push   esi
  5043c1:	8b f1                	mov    esi,ecx
  5043c3:	e8 48 20 f6 ff       	call   0x466410
  5043c8:	85 c0                	test   eax,eax
  5043ca:	74 17                	je     0x5043e3
  5043cc:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5043d0:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  5043d3:	8b 0e                	mov    ecx,DWORD PTR [esi]
  5043d5:	89 06                	mov    DWORD PTR [esi],eax
  5043d7:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5043da:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5043dd:	89 08                	mov    DWORD PTR [eax],ecx
  5043df:	5e                   	pop    esi
  5043e0:	c2 04 00             	ret    0x4
  5043e3:	8b 0e                	mov    ecx,DWORD PTR [esi]
  5043e5:	33 c0                	xor    eax,eax
  5043e7:	89 06                	mov    DWORD PTR [esi],eax
  5043e9:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5043ec:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5043ef:	89 08                	mov    DWORD PTR [eax],ecx
  5043f1:	5e                   	pop    esi
  5043f2:	c2 04 00             	ret    0x4
  5043f5:	cc                   	int3
  5043f6:	cc                   	int3
  5043f7:	cc                   	int3
  5043f8:	cc                   	int3
  5043f9:	cc                   	int3
  5043fa:	cc                   	int3
  5043fb:	cc                   	int3
  5043fc:	cc                   	int3
  5043fd:	cc                   	int3
  5043fe:	cc                   	int3
  5043ff:	cc                   	int3
  504400:	8b 01                	mov    eax,DWORD PTR [ecx]
  504402:	c3                   	ret
  504403:	cc                   	int3
  504404:	cc                   	int3
  504405:	cc                   	int3
  504406:	cc                   	int3
  504407:	cc                   	int3
  504408:	cc                   	int3
  504409:	cc                   	int3
  50440a:	cc                   	int3
  50440b:	cc                   	int3
  50440c:	cc                   	int3
  50440d:	cc                   	int3
  50440e:	cc                   	int3
  50440f:	cc                   	int3
  504410:	8b 01                	mov    eax,DWORD PTR [ecx]
  504412:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504416:	56                   	push   esi
  504417:	8b 32                	mov    esi,DWORD PTR [edx]
  504419:	33 c9                	xor    ecx,ecx
  50441b:	3b c6                	cmp    eax,esi
  50441d:	0f 95 c1             	setne  cl
  504420:	8a c1                	mov    al,cl
  504422:	5e                   	pop    esi
  504423:	c2 04 00             	ret    0x4
  504426:	cc                   	int3
  504427:	cc                   	int3
  504428:	cc                   	int3
  504429:	cc                   	int3
  50442a:	cc                   	int3
  50442b:	cc                   	int3
  50442c:	cc                   	int3
  50442d:	cc                   	int3
  50442e:	cc                   	int3
  50442f:	cc                   	int3
  504430:	8b 01                	mov    eax,DWORD PTR [ecx]
  504432:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504436:	56                   	push   esi
  504437:	8b 32                	mov    esi,DWORD PTR [edx]
  504439:	33 c9                	xor    ecx,ecx
  50443b:	3b c6                	cmp    eax,esi
  50443d:	0f 95 c1             	setne  cl
  504440:	8a c1                	mov    al,cl
  504442:	5e                   	pop    esi
  504443:	c2 04 00             	ret    0x4
  504446:	cc                   	int3
  504447:	cc                   	int3
  504448:	cc                   	int3
  504449:	cc                   	int3
  50444a:	cc                   	int3
  50444b:	cc                   	int3
  50444c:	cc                   	int3
  50444d:	cc                   	int3
  50444e:	cc                   	int3
  50444f:	cc                   	int3
  504450:	8b 01                	mov    eax,DWORD PTR [ecx]
  504452:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504456:	56                   	push   esi
  504457:	8b 32                	mov    esi,DWORD PTR [edx]
  504459:	33 c9                	xor    ecx,ecx
  50445b:	3b c6                	cmp    eax,esi
  50445d:	0f 95 c1             	setne  cl
  504460:	8a c1                	mov    al,cl
  504462:	5e                   	pop    esi
  504463:	c2 04 00             	ret    0x4
  504466:	cc                   	int3
  504467:	cc                   	int3
  504468:	cc                   	int3
  504469:	cc                   	int3
  50446a:	cc                   	int3
  50446b:	cc                   	int3
  50446c:	cc                   	int3
  50446d:	cc                   	int3
  50446e:	cc                   	int3
  50446f:	cc                   	int3
  504470:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  504475:	56                   	push   esi
  504476:	8b f1                	mov    esi,ecx
  504478:	74 13                	je     0x50448d
  50447a:	85 f6                	test   esi,esi
  50447c:	74 0f                	je     0x50448d
  50447e:	6a 00                	push   0x0
  504480:	6a 30                	push   0x30
  504482:	56                   	push   esi
  504483:	b9 30 5b 92 00       	mov    ecx,0x925b30
  504488:	e8 e3 be 0c 00       	call   0x5d0370
  50448d:	8b c6                	mov    eax,esi
  50448f:	5e                   	pop    esi
  504490:	c2 04 00             	ret    0x4
  504493:	cc                   	int3
  504494:	cc                   	int3
  504495:	cc                   	int3
  504496:	cc                   	int3
  504497:	cc                   	int3
  504498:	cc                   	int3
  504499:	cc                   	int3
  50449a:	cc                   	int3
  50449b:	cc                   	int3
  50449c:	cc                   	int3
  50449d:	cc                   	int3
  50449e:	cc                   	int3
  50449f:	cc                   	int3
  5044a0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5044a5:	56                   	push   esi
  5044a6:	8b f1                	mov    esi,ecx
  5044a8:	74 09                	je     0x5044b3
  5044aa:	56                   	push   esi
  5044ab:	e8 50 e6 14 00       	call   0x652b00
  5044b0:	83 c4 04             	add    esp,0x4
  5044b3:	8b c6                	mov    eax,esi
  5044b5:	5e                   	pop    esi
  5044b6:	c2 04 00             	ret    0x4
  5044b9:	cc                   	int3
  5044ba:	cc                   	int3
  5044bb:	cc                   	int3
  5044bc:	cc                   	int3
  5044bd:	cc                   	int3
  5044be:	cc                   	int3
  5044bf:	cc                   	int3
  5044c0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5044c5:	56                   	push   esi
  5044c6:	8b f1                	mov    esi,ecx
  5044c8:	74 09                	je     0x5044d3
  5044ca:	56                   	push   esi
  5044cb:	e8 30 e6 14 00       	call   0x652b00
  5044d0:	83 c4 04             	add    esp,0x4
  5044d3:	8b c6                	mov    eax,esi
  5044d5:	5e                   	pop    esi
  5044d6:	c2 04 00             	ret    0x4
  5044d9:	cc                   	int3
  5044da:	cc                   	int3
  5044db:	cc                   	int3
  5044dc:	cc                   	int3
  5044dd:	cc                   	int3
  5044de:	cc                   	int3
  5044df:	cc                   	int3
  5044e0:	c3                   	ret
  5044e1:	cc                   	int3
  5044e2:	cc                   	int3
  5044e3:	cc                   	int3
  5044e4:	cc                   	int3
  5044e5:	cc                   	int3
  5044e6:	cc                   	int3
  5044e7:	cc                   	int3
  5044e8:	cc                   	int3
  5044e9:	cc                   	int3
  5044ea:	cc                   	int3
  5044eb:	cc                   	int3
  5044ec:	cc                   	int3
  5044ed:	cc                   	int3
  5044ee:	cc                   	int3
  5044ef:	cc                   	int3
  5044f0:	c3                   	ret
  5044f1:	cc                   	int3
  5044f2:	cc                   	int3
  5044f3:	cc                   	int3
  5044f4:	cc                   	int3
  5044f5:	cc                   	int3
  5044f6:	cc                   	int3
  5044f7:	cc                   	int3
  5044f8:	cc                   	int3
  5044f9:	cc                   	int3
  5044fa:	cc                   	int3
  5044fb:	cc                   	int3
  5044fc:	cc                   	int3
  5044fd:	cc                   	int3
  5044fe:	cc                   	int3
  5044ff:	cc                   	int3
  504500:	c3                   	ret
  504501:	cc                   	int3
  504502:	cc                   	int3
  504503:	cc                   	int3
  504504:	cc                   	int3
  504505:	cc                   	int3
  504506:	cc                   	int3
  504507:	cc                   	int3
  504508:	cc                   	int3
  504509:	cc                   	int3
  50450a:	cc                   	int3
  50450b:	cc                   	int3
  50450c:	cc                   	int3
  50450d:	cc                   	int3
  50450e:	cc                   	int3
  50450f:	cc                   	int3
  504510:	c3                   	ret
  504511:	cc                   	int3
  504512:	cc                   	int3
  504513:	cc                   	int3
  504514:	cc                   	int3
  504515:	cc                   	int3
  504516:	cc                   	int3
  504517:	cc                   	int3
  504518:	cc                   	int3
  504519:	cc                   	int3
  50451a:	cc                   	int3
  50451b:	cc                   	int3
  50451c:	cc                   	int3
  50451d:	cc                   	int3
  50451e:	cc                   	int3
  50451f:	cc                   	int3
  504520:	c3                   	ret
  504521:	cc                   	int3
  504522:	cc                   	int3
  504523:	cc                   	int3
  504524:	cc                   	int3
  504525:	cc                   	int3
  504526:	cc                   	int3
  504527:	cc                   	int3
  504528:	cc                   	int3
  504529:	cc                   	int3
  50452a:	cc                   	int3
  50452b:	cc                   	int3
  50452c:	cc                   	int3
  50452d:	cc                   	int3
  50452e:	cc                   	int3
  50452f:	cc                   	int3
  504530:	c3                   	ret
  504531:	cc                   	int3
  504532:	cc                   	int3
  504533:	cc                   	int3
  504534:	cc                   	int3
  504535:	cc                   	int3
  504536:	cc                   	int3
  504537:	cc                   	int3
  504538:	cc                   	int3
  504539:	cc                   	int3
  50453a:	cc                   	int3
  50453b:	cc                   	int3
  50453c:	cc                   	int3
  50453d:	cc                   	int3
  50453e:	cc                   	int3
  50453f:	cc                   	int3
  504540:	c3                   	ret
  504541:	cc                   	int3
  504542:	cc                   	int3
  504543:	cc                   	int3
  504544:	cc                   	int3
  504545:	cc                   	int3
  504546:	cc                   	int3
  504547:	cc                   	int3
  504548:	cc                   	int3
  504549:	cc                   	int3
  50454a:	cc                   	int3
  50454b:	cc                   	int3
  50454c:	cc                   	int3
  50454d:	cc                   	int3
  50454e:	cc                   	int3
  50454f:	cc                   	int3
  504550:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  504554:	83 c0 0c             	add    eax,0xc
  504557:	c3                   	ret
  504558:	cc                   	int3
  504559:	cc                   	int3
  50455a:	cc                   	int3
  50455b:	cc                   	int3
  50455c:	cc                   	int3
  50455d:	cc                   	int3
  50455e:	cc                   	int3
  50455f:	cc                   	int3
  504560:	53                   	push   ebx
  504561:	56                   	push   esi
  504562:	57                   	push   edi
  504563:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  504567:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50456a:	84 c0                	test   al,al
  50456c:	8b d9                	mov    ebx,ecx
  50456e:	8b f7                	mov    esi,edi
  504570:	75 29                	jne    0x50459b
  504572:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  504575:	50                   	push   eax
  504576:	8b cb                	mov    ecx,ebx
  504578:	e8 e3 ff ff ff       	call   0x504560
  50457d:	85 ff                	test   edi,edi
  50457f:	8b 36                	mov    esi,DWORD PTR [esi]
  504581:	74 0f                	je     0x504592
  504583:	6a 00                	push   0x0
  504585:	6a 18                	push   0x18
  504587:	57                   	push   edi
  504588:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50458d:	e8 de bd 0c 00       	call   0x5d0370
  504592:	8a 46 15             	mov    al,BYTE PTR [esi+0x15]
  504595:	84 c0                	test   al,al
  504597:	8b fe                	mov    edi,esi
  504599:	74 d7                	je     0x504572
  50459b:	5f                   	pop    edi
  50459c:	5e                   	pop    esi
  50459d:	5b                   	pop    ebx
  50459e:	c2 04 00             	ret    0x4
  5045a1:	cc                   	int3
  5045a2:	cc                   	int3
  5045a3:	cc                   	int3
  5045a4:	cc                   	int3
  5045a5:	cc                   	int3
  5045a6:	cc                   	int3
  5045a7:	cc                   	int3
  5045a8:	cc                   	int3
  5045a9:	cc                   	int3
  5045aa:	cc                   	int3
  5045ab:	cc                   	int3
  5045ac:	cc                   	int3
  5045ad:	cc                   	int3
  5045ae:	cc                   	int3
  5045af:	cc                   	int3
  5045b0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5045b3:	c3                   	ret
  5045b4:	cc                   	int3
  5045b5:	cc                   	int3
  5045b6:	cc                   	int3
  5045b7:	cc                   	int3
  5045b8:	cc                   	int3
  5045b9:	cc                   	int3
  5045ba:	cc                   	int3
  5045bb:	cc                   	int3
  5045bc:	cc                   	int3
  5045bd:	cc                   	int3
  5045be:	cc                   	int3
  5045bf:	cc                   	int3
  5045c0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5045c3:	83 c0 08             	add    eax,0x8
  5045c6:	c3                   	ret
  5045c7:	cc                   	int3
  5045c8:	cc                   	int3
  5045c9:	cc                   	int3
  5045ca:	cc                   	int3
  5045cb:	cc                   	int3
  5045cc:	cc                   	int3
  5045cd:	cc                   	int3
  5045ce:	cc                   	int3
  5045cf:	cc                   	int3
  5045d0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5045d3:	83 c0 04             	add    eax,0x4
  5045d6:	c3                   	ret
  5045d7:	cc                   	int3
  5045d8:	cc                   	int3
  5045d9:	cc                   	int3
  5045da:	cc                   	int3
  5045db:	cc                   	int3
  5045dc:	cc                   	int3
  5045dd:	cc                   	int3
  5045de:	cc                   	int3
  5045df:	cc                   	int3
  5045e0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5045e4:	83 c0 0c             	add    eax,0xc
  5045e7:	c3                   	ret
  5045e8:	cc                   	int3
  5045e9:	cc                   	int3
  5045ea:	cc                   	int3
  5045eb:	cc                   	int3
  5045ec:	cc                   	int3
  5045ed:	cc                   	int3
  5045ee:	cc                   	int3
  5045ef:	cc                   	int3
  5045f0:	b8 ff ff ff 1f       	mov    eax,0x1fffffff
  5045f5:	c3                   	ret
  5045f6:	cc                   	int3
  5045f7:	cc                   	int3
  5045f8:	cc                   	int3
  5045f9:	cc                   	int3
  5045fa:	cc                   	int3
  5045fb:	cc                   	int3
  5045fc:	cc                   	int3
  5045fd:	cc                   	int3
  5045fe:	cc                   	int3
  5045ff:	cc                   	int3
  504600:	8b c1                	mov    eax,ecx
  504602:	c2 04 00             	ret    0x4
  504605:	cc                   	int3
  504606:	cc                   	int3
  504607:	cc                   	int3
  504608:	cc                   	int3
  504609:	cc                   	int3
  50460a:	cc                   	int3
  50460b:	cc                   	int3
  50460c:	cc                   	int3
  50460d:	cc                   	int3
  50460e:	cc                   	int3
  50460f:	cc                   	int3
  504610:	8b c1                	mov    eax,ecx
  504612:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504616:	89 08                	mov    DWORD PTR [eax],ecx
  504618:	c2 04 00             	ret    0x4
  50461b:	cc                   	int3
  50461c:	cc                   	int3
  50461d:	cc                   	int3
  50461e:	cc                   	int3
  50461f:	cc                   	int3
  504620:	8b c1                	mov    eax,ecx
  504622:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504626:	89 08                	mov    DWORD PTR [eax],ecx
  504628:	c2 04 00             	ret    0x4
  50462b:	cc                   	int3
  50462c:	cc                   	int3
  50462d:	cc                   	int3
  50462e:	cc                   	int3
  50462f:	cc                   	int3
  504630:	8b 01                	mov    eax,DWORD PTR [ecx]
  504632:	83 c0 0c             	add    eax,0xc
  504635:	c3                   	ret
  504636:	cc                   	int3
  504637:	cc                   	int3
  504638:	cc                   	int3
  504639:	cc                   	int3
  50463a:	cc                   	int3
  50463b:	cc                   	int3
  50463c:	cc                   	int3
  50463d:	cc                   	int3
  50463e:	cc                   	int3
  50463f:	cc                   	int3
  504640:	8b c1                	mov    eax,ecx
  504642:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504646:	89 08                	mov    DWORD PTR [eax],ecx
  504648:	c2 04 00             	ret    0x4
  50464b:	cc                   	int3
  50464c:	cc                   	int3
  50464d:	cc                   	int3
  50464e:	cc                   	int3
  50464f:	cc                   	int3
  504650:	8b 01                	mov    eax,DWORD PTR [ecx]
  504652:	83 c0 0c             	add    eax,0xc
  504655:	c3                   	ret
  504656:	cc                   	int3
  504657:	cc                   	int3
  504658:	cc                   	int3
  504659:	cc                   	int3
  50465a:	cc                   	int3
  50465b:	cc                   	int3
  50465c:	cc                   	int3
  50465d:	cc                   	int3
  50465e:	cc                   	int3
  50465f:	cc                   	int3
  504660:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  504663:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  504666:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  504669:	84 d2                	test   dl,dl
  50466b:	75 1d                	jne    0x50468a
  50466d:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504671:	8b 12                	mov    edx,DWORD PTR [edx]
  504673:	53                   	push   ebx
  504674:	39 51 0c             	cmp    DWORD PTR [ecx+0xc],edx
  504677:	73 05                	jae    0x50467e
  504679:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  50467c:	eb 04                	jmp    0x504682
  50467e:	8b c1                	mov    eax,ecx
  504680:	8b 09                	mov    ecx,DWORD PTR [ecx]
  504682:	8a 59 15             	mov    bl,BYTE PTR [ecx+0x15]
  504685:	84 db                	test   bl,bl
  504687:	74 eb                	je     0x504674
  504689:	5b                   	pop    ebx
  50468a:	c2 04 00             	ret    0x4
  50468d:	cc                   	int3
  50468e:	cc                   	int3
  50468f:	cc                   	int3
  504690:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  504693:	8b 08                	mov    ecx,DWORD PTR [eax]
  504695:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  504699:	89 08                	mov    DWORD PTR [eax],ecx
  50469b:	c2 04 00             	ret    0x4
  50469e:	cc                   	int3
  50469f:	cc                   	int3
  5046a0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5046a3:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5046a6:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  5046a9:	84 d2                	test   dl,dl
  5046ab:	75 1d                	jne    0x5046ca
  5046ad:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  5046b1:	8b 12                	mov    edx,DWORD PTR [edx]
  5046b3:	53                   	push   ebx
  5046b4:	39 51 0c             	cmp    DWORD PTR [ecx+0xc],edx
  5046b7:	73 05                	jae    0x5046be
  5046b9:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  5046bc:	eb 04                	jmp    0x5046c2
  5046be:	8b c1                	mov    eax,ecx
  5046c0:	8b 09                	mov    ecx,DWORD PTR [ecx]
  5046c2:	8a 59 15             	mov    bl,BYTE PTR [ecx+0x15]
  5046c5:	84 db                	test   bl,bl
  5046c7:	74 eb                	je     0x5046b4
  5046c9:	5b                   	pop    ebx
  5046ca:	c2 04 00             	ret    0x4
  5046cd:	cc                   	int3
  5046ce:	cc                   	int3
  5046cf:	cc                   	int3
  5046d0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5046d2:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5046d6:	8d 14 c8             	lea    edx,[eax+ecx*8]
  5046d9:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5046dd:	89 10                	mov    DWORD PTR [eax],edx
  5046df:	c2 08 00             	ret    0x8
  5046e2:	cc                   	int3
  5046e3:	cc                   	int3
  5046e4:	cc                   	int3
  5046e5:	cc                   	int3
  5046e6:	cc                   	int3
  5046e7:	cc                   	int3
  5046e8:	cc                   	int3
  5046e9:	cc                   	int3
  5046ea:	cc                   	int3
  5046eb:	cc                   	int3
  5046ec:	cc                   	int3
  5046ed:	cc                   	int3
  5046ee:	cc                   	int3
  5046ef:	cc                   	int3
  5046f0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5046f2:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5046f6:	2b 01                	sub    eax,DWORD PTR [ecx]
  5046f8:	c1 f8 03             	sar    eax,0x3
  5046fb:	c2 04 00             	ret    0x4
  5046fe:	cc                   	int3
  5046ff:	cc                   	int3
  504700:	8b c1                	mov    eax,ecx
  504702:	c7 00 00 00 00 00    	mov    DWORD PTR [eax],0x0
  504708:	c3                   	ret
  504709:	cc                   	int3
  50470a:	cc                   	int3
  50470b:	cc                   	int3
  50470c:	cc                   	int3
  50470d:	cc                   	int3
  50470e:	cc                   	int3
  50470f:	cc                   	int3
  504710:	8b c1                	mov    eax,ecx
  504712:	c7 00 00 00 00 00    	mov    DWORD PTR [eax],0x0
  504718:	c3                   	ret
  504719:	cc                   	int3
  50471a:	cc                   	int3
  50471b:	cc                   	int3
  50471c:	cc                   	int3
  50471d:	cc                   	int3
  50471e:	cc                   	int3
  50471f:	cc                   	int3
  504720:	b8 ff ff ff 1f       	mov    eax,0x1fffffff
  504725:	c3                   	ret
  504726:	cc                   	int3
  504727:	cc                   	int3
  504728:	cc                   	int3
  504729:	cc                   	int3
  50472a:	cc                   	int3
  50472b:	cc                   	int3
  50472c:	cc                   	int3
  50472d:	cc                   	int3
  50472e:	cc                   	int3
  50472f:	cc                   	int3
  504730:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504734:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  504737:	53                   	push   ebx
  504738:	56                   	push   esi
  504739:	8b 30                	mov    esi,DWORD PTR [eax]
  50473b:	89 72 08             	mov    DWORD PTR [edx+0x8],esi
  50473e:	8b 30                	mov    esi,DWORD PTR [eax]
  504740:	8a 5e 15             	mov    bl,BYTE PTR [esi+0x15]
  504743:	84 db                	test   bl,bl
  504745:	75 03                	jne    0x50474a
  504747:	89 56 04             	mov    DWORD PTR [esi+0x4],edx
  50474a:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  50474d:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  504750:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  504753:	3b 51 04             	cmp    edx,DWORD PTR [ecx+0x4]
  504756:	75 0d                	jne    0x504765
  504758:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50475b:	5e                   	pop    esi
  50475c:	89 10                	mov    DWORD PTR [eax],edx
  50475e:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  504761:	5b                   	pop    ebx
  504762:	c2 04 00             	ret    0x4
  504765:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  504768:	3b 11                	cmp    edx,DWORD PTR [ecx]
  50476a:	75 0c                	jne    0x504778
  50476c:	89 01                	mov    DWORD PTR [ecx],eax
  50476e:	5e                   	pop    esi
  50476f:	89 10                	mov    DWORD PTR [eax],edx
  504771:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  504774:	5b                   	pop    ebx
  504775:	c2 04 00             	ret    0x4
  504778:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  50477b:	5e                   	pop    esi
  50477c:	89 10                	mov    DWORD PTR [eax],edx
  50477e:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  504781:	5b                   	pop    ebx
  504782:	c2 04 00             	ret    0x4
  504785:	cc                   	int3
  504786:	cc                   	int3
  504787:	cc                   	int3
  504788:	cc                   	int3
  504789:	cc                   	int3
  50478a:	cc                   	int3
  50478b:	cc                   	int3
  50478c:	cc                   	int3
  50478d:	cc                   	int3
  50478e:	cc                   	int3
  50478f:	cc                   	int3
  504790:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504794:	8b 02                	mov    eax,DWORD PTR [edx]
  504796:	53                   	push   ebx
  504797:	56                   	push   esi
  504798:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  50479b:	89 32                	mov    DWORD PTR [edx],esi
  50479d:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  5047a0:	8a 5e 15             	mov    bl,BYTE PTR [esi+0x15]
  5047a3:	84 db                	test   bl,bl
  5047a5:	75 03                	jne    0x5047aa
  5047a7:	89 56 04             	mov    DWORD PTR [esi+0x4],edx
  5047aa:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  5047ad:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5047b0:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  5047b3:	3b 51 04             	cmp    edx,DWORD PTR [ecx+0x4]
  5047b6:	75 0e                	jne    0x5047c6
  5047b8:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5047bb:	5e                   	pop    esi
  5047bc:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  5047bf:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  5047c2:	5b                   	pop    ebx
  5047c3:	c2 04 00             	ret    0x4
  5047c6:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  5047c9:	3b 51 08             	cmp    edx,DWORD PTR [ecx+0x8]
  5047cc:	75 0e                	jne    0x5047dc
  5047ce:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  5047d1:	5e                   	pop    esi
  5047d2:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  5047d5:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  5047d8:	5b                   	pop    ebx
  5047d9:	c2 04 00             	ret    0x4
  5047dc:	89 01                	mov    DWORD PTR [ecx],eax
  5047de:	5e                   	pop    esi
  5047df:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  5047e2:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  5047e5:	5b                   	pop    ebx
  5047e6:	c2 04 00             	ret    0x4
  5047e9:	cc                   	int3
  5047ea:	cc                   	int3
  5047eb:	cc                   	int3
  5047ec:	cc                   	int3
  5047ed:	cc                   	int3
  5047ee:	cc                   	int3
  5047ef:	cc                   	int3
  5047f0:	6a 00                	push   0x0
  5047f2:	6a 18                	push   0x18
  5047f4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5047f9:	e8 d2 e1 0c 00       	call   0x5d29d0
  5047fe:	85 c0                	test   eax,eax
  504800:	74 06                	je     0x504808
  504802:	c7 00 00 00 00 00    	mov    DWORD PTR [eax],0x0
  504808:	8d 48 04             	lea    ecx,[eax+0x4]
  50480b:	85 c9                	test   ecx,ecx
  50480d:	74 06                	je     0x504815
  50480f:	c7 01 00 00 00 00    	mov    DWORD PTR [ecx],0x0
  504815:	8d 48 08             	lea    ecx,[eax+0x8]
  504818:	85 c9                	test   ecx,ecx
  50481a:	74 06                	je     0x504822
  50481c:	c7 01 00 00 00 00    	mov    DWORD PTR [ecx],0x0
  504822:	c6 40 14 01          	mov    BYTE PTR [eax+0x14],0x1
  504826:	c6 40 15 00          	mov    BYTE PTR [eax+0x15],0x0
  50482a:	c3                   	ret
  50482b:	cc                   	int3
  50482c:	cc                   	int3
  50482d:	cc                   	int3
  50482e:	cc                   	int3
  50482f:	cc                   	int3
  504830:	6a 00                	push   0x0
  504832:	6a 18                	push   0x18
  504834:	b9 30 5b 92 00       	mov    ecx,0x925b30
  504839:	e8 92 e1 0c 00       	call   0x5d29d0
  50483e:	85 c0                	test   eax,eax
  504840:	74 2e                	je     0x504870
  504842:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504846:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50484a:	89 08                	mov    DWORD PTR [eax],ecx
  50484c:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  504850:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  504853:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  504857:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  50485a:	8b 11                	mov    edx,DWORD PTR [ecx]
  50485c:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  50485f:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  504862:	8a 54 24 14          	mov    dl,BYTE PTR [esp+0x14]
  504866:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  504869:	88 50 14             	mov    BYTE PTR [eax+0x14],dl
  50486c:	c6 40 15 00          	mov    BYTE PTR [eax+0x15],0x0
  504870:	c2 14 00             	ret    0x14
  504873:	cc                   	int3
  504874:	cc                   	int3
  504875:	cc                   	int3
  504876:	cc                   	int3
  504877:	cc                   	int3
  504878:	cc                   	int3
  504879:	cc                   	int3
  50487a:	cc                   	int3
  50487b:	cc                   	int3
  50487c:	cc                   	int3
  50487d:	cc                   	int3
  50487e:	cc                   	int3
  50487f:	cc                   	int3
  504880:	b8 ff ff ff 1f       	mov    eax,0x1fffffff
  504885:	c3                   	ret
  504886:	cc                   	int3
  504887:	cc                   	int3
  504888:	cc                   	int3
  504889:	cc                   	int3
  50488a:	cc                   	int3
  50488b:	cc                   	int3
  50488c:	cc                   	int3
  50488d:	cc                   	int3
  50488e:	cc                   	int3
  50488f:	cc                   	int3
  504890:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504894:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  504897:	53                   	push   ebx
  504898:	56                   	push   esi
  504899:	8b 30                	mov    esi,DWORD PTR [eax]
  50489b:	89 72 08             	mov    DWORD PTR [edx+0x8],esi
  50489e:	8b 30                	mov    esi,DWORD PTR [eax]
  5048a0:	8a 5e 15             	mov    bl,BYTE PTR [esi+0x15]
  5048a3:	84 db                	test   bl,bl
  5048a5:	75 03                	jne    0x5048aa
  5048a7:	89 56 04             	mov    DWORD PTR [esi+0x4],edx
  5048aa:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  5048ad:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  5048b0:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  5048b3:	3b 51 04             	cmp    edx,DWORD PTR [ecx+0x4]
  5048b6:	75 0d                	jne    0x5048c5
  5048b8:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5048bb:	5e                   	pop    esi
  5048bc:	89 10                	mov    DWORD PTR [eax],edx
  5048be:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  5048c1:	5b                   	pop    ebx
  5048c2:	c2 04 00             	ret    0x4
  5048c5:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  5048c8:	3b 11                	cmp    edx,DWORD PTR [ecx]
  5048ca:	75 0c                	jne    0x5048d8
  5048cc:	89 01                	mov    DWORD PTR [ecx],eax
  5048ce:	5e                   	pop    esi
  5048cf:	89 10                	mov    DWORD PTR [eax],edx
  5048d1:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  5048d4:	5b                   	pop    ebx
  5048d5:	c2 04 00             	ret    0x4
  5048d8:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  5048db:	5e                   	pop    esi
  5048dc:	89 10                	mov    DWORD PTR [eax],edx
  5048de:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  5048e1:	5b                   	pop    ebx
  5048e2:	c2 04 00             	ret    0x4
  5048e5:	cc                   	int3
  5048e6:	cc                   	int3
  5048e7:	cc                   	int3
  5048e8:	cc                   	int3
  5048e9:	cc                   	int3
  5048ea:	cc                   	int3
  5048eb:	cc                   	int3
  5048ec:	cc                   	int3
  5048ed:	cc                   	int3
  5048ee:	cc                   	int3
  5048ef:	cc                   	int3
  5048f0:	6a 00                	push   0x0
  5048f2:	6a 18                	push   0x18
  5048f4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5048f9:	e8 d2 e0 0c 00       	call   0x5d29d0
  5048fe:	85 c0                	test   eax,eax
  504900:	74 06                	je     0x504908
  504902:	c7 00 00 00 00 00    	mov    DWORD PTR [eax],0x0
  504908:	8d 48 04             	lea    ecx,[eax+0x4]
  50490b:	85 c9                	test   ecx,ecx
  50490d:	74 06                	je     0x504915
  50490f:	c7 01 00 00 00 00    	mov    DWORD PTR [ecx],0x0
  504915:	8d 48 08             	lea    ecx,[eax+0x8]
  504918:	85 c9                	test   ecx,ecx
  50491a:	74 06                	je     0x504922
  50491c:	c7 01 00 00 00 00    	mov    DWORD PTR [ecx],0x0
  504922:	c6 40 14 01          	mov    BYTE PTR [eax+0x14],0x1
  504926:	c6 40 15 00          	mov    BYTE PTR [eax+0x15],0x0
  50492a:	c3                   	ret
  50492b:	cc                   	int3
  50492c:	cc                   	int3
  50492d:	cc                   	int3
  50492e:	cc                   	int3
  50492f:	cc                   	int3
  504930:	6a 00                	push   0x0
  504932:	6a 18                	push   0x18
  504934:	b9 30 5b 92 00       	mov    ecx,0x925b30
  504939:	e8 92 e0 0c 00       	call   0x5d29d0
  50493e:	85 c0                	test   eax,eax
  504940:	74 2e                	je     0x504970
  504942:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504946:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50494a:	89 08                	mov    DWORD PTR [eax],ecx
  50494c:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  504950:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  504953:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  504957:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  50495a:	8b 11                	mov    edx,DWORD PTR [ecx]
  50495c:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  50495f:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  504962:	8a 54 24 14          	mov    dl,BYTE PTR [esp+0x14]
  504966:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  504969:	88 50 14             	mov    BYTE PTR [eax+0x14],dl
  50496c:	c6 40 15 00          	mov    BYTE PTR [eax+0x15],0x0
  504970:	c2 14 00             	ret    0x14
  504973:	cc                   	int3
  504974:	cc                   	int3
  504975:	cc                   	int3
  504976:	cc                   	int3
  504977:	cc                   	int3
  504978:	cc                   	int3
  504979:	cc                   	int3
  50497a:	cc                   	int3
  50497b:	cc                   	int3
  50497c:	cc                   	int3
  50497d:	cc                   	int3
  50497e:	cc                   	int3
  50497f:	cc                   	int3
  504980:	56                   	push   esi
  504981:	8b f1                	mov    esi,ecx
  504983:	e8 98 bc ff ff       	call   0x500620
  504988:	8b c6                	mov    eax,esi
  50498a:	5e                   	pop    esi
  50498b:	c3                   	ret
  50498c:	cc                   	int3
  50498d:	cc                   	int3
  50498e:	cc                   	int3
  50498f:	cc                   	int3
  504990:	8b 01                	mov    eax,DWORD PTR [ecx]
  504992:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  504995:	84 d2                	test   dl,dl
  504997:	75 4d                	jne    0x5049e6
  504999:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50499c:	53                   	push   ebx
  50499d:	8a 5a 15             	mov    bl,BYTE PTR [edx+0x15]
  5049a0:	84 db                	test   bl,bl
  5049a2:	75 1b                	jne    0x5049bf
  5049a4:	8b 02                	mov    eax,DWORD PTR [edx]
  5049a6:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5049a9:	84 db                	test   bl,bl
  5049ab:	75 0e                	jne    0x5049bb
  5049ad:	8d 49 00             	lea    ecx,[ecx+0x0]
  5049b0:	8b d0                	mov    edx,eax
  5049b2:	8b 02                	mov    eax,DWORD PTR [edx]
  5049b4:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5049b7:	84 db                	test   bl,bl
  5049b9:	74 f5                	je     0x5049b0
  5049bb:	89 11                	mov    DWORD PTR [ecx],edx
  5049bd:	5b                   	pop    ebx
  5049be:	c3                   	ret
  5049bf:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5049c2:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5049c5:	84 d2                	test   dl,dl
  5049c7:	75 1a                	jne    0x5049e3
  5049c9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  5049d0:	8b 11                	mov    edx,DWORD PTR [ecx]
  5049d2:	3b 50 08             	cmp    edx,DWORD PTR [eax+0x8]
  5049d5:	75 0c                	jne    0x5049e3
  5049d7:	89 01                	mov    DWORD PTR [ecx],eax
  5049d9:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5049dc:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5049df:	84 d2                	test   dl,dl
  5049e1:	74 ed                	je     0x5049d0
  5049e3:	89 01                	mov    DWORD PTR [ecx],eax
  5049e5:	5b                   	pop    ebx
  5049e6:	c3                   	ret
  5049e7:	cc                   	int3
  5049e8:	cc                   	int3
  5049e9:	cc                   	int3
  5049ea:	cc                   	int3
  5049eb:	cc                   	int3
  5049ec:	cc                   	int3
  5049ed:	cc                   	int3
  5049ee:	cc                   	int3
  5049ef:	cc                   	int3
  5049f0:	56                   	push   esi
  5049f1:	8b f1                	mov    esi,ecx
  5049f3:	e8 e8 bc ff ff       	call   0x5006e0
  5049f8:	8b c6                	mov    eax,esi
  5049fa:	5e                   	pop    esi
  5049fb:	c3                   	ret
  5049fc:	cc                   	int3
  5049fd:	cc                   	int3
  5049fe:	cc                   	int3
  5049ff:	cc                   	int3
  504a00:	56                   	push   esi
  504a01:	8b f1                	mov    esi,ecx
  504a03:	e8 78 bc ff ff       	call   0x500680
  504a08:	8b c6                	mov    eax,esi
  504a0a:	5e                   	pop    esi
  504a0b:	c3                   	ret
  504a0c:	cc                   	int3
  504a0d:	cc                   	int3
  504a0e:	cc                   	int3
  504a0f:	cc                   	int3
  504a10:	8b c1                	mov    eax,ecx
  504a12:	c2 08 00             	ret    0x8
  504a15:	cc                   	int3
  504a16:	cc                   	int3
  504a17:	cc                   	int3
  504a18:	cc                   	int3
  504a19:	cc                   	int3
  504a1a:	cc                   	int3
  504a1b:	cc                   	int3
  504a1c:	cc                   	int3
  504a1d:	cc                   	int3
  504a1e:	cc                   	int3
  504a1f:	cc                   	int3
  504a20:	53                   	push   ebx
  504a21:	56                   	push   esi
  504a22:	57                   	push   edi
  504a23:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  504a27:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  504a2a:	84 c0                	test   al,al
  504a2c:	8b d9                	mov    ebx,ecx
  504a2e:	8b f7                	mov    esi,edi
  504a30:	75 29                	jne    0x504a5b
  504a32:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  504a35:	50                   	push   eax
  504a36:	8b cb                	mov    ecx,ebx
  504a38:	e8 e3 ff ff ff       	call   0x504a20
  504a3d:	85 ff                	test   edi,edi
  504a3f:	8b 36                	mov    esi,DWORD PTR [esi]
  504a41:	74 0f                	je     0x504a52
  504a43:	6a 00                	push   0x0
  504a45:	6a 18                	push   0x18
  504a47:	57                   	push   edi
  504a48:	b9 30 5b 92 00       	mov    ecx,0x925b30
  504a4d:	e8 1e b9 0c 00       	call   0x5d0370
  504a52:	8a 46 15             	mov    al,BYTE PTR [esi+0x15]
  504a55:	84 c0                	test   al,al
  504a57:	8b fe                	mov    edi,esi
  504a59:	74 d7                	je     0x504a32
  504a5b:	5f                   	pop    edi
  504a5c:	5e                   	pop    esi
  504a5d:	5b                   	pop    ebx
  504a5e:	c2 04 00             	ret    0x4
  504a61:	cc                   	int3
  504a62:	cc                   	int3
  504a63:	cc                   	int3
  504a64:	cc                   	int3
  504a65:	cc                   	int3
  504a66:	cc                   	int3
  504a67:	cc                   	int3
  504a68:	cc                   	int3
  504a69:	cc                   	int3
  504a6a:	cc                   	int3
  504a6b:	cc                   	int3
  504a6c:	cc                   	int3
  504a6d:	cc                   	int3
  504a6e:	cc                   	int3
  504a6f:	cc                   	int3
  504a70:	8b c1                	mov    eax,ecx
  504a72:	c2 08 00             	ret    0x8
  504a75:	cc                   	int3
  504a76:	cc                   	int3
  504a77:	cc                   	int3
  504a78:	cc                   	int3
  504a79:	cc                   	int3
  504a7a:	cc                   	int3
  504a7b:	cc                   	int3
  504a7c:	cc                   	int3
  504a7d:	cc                   	int3
  504a7e:	cc                   	int3
  504a7f:	cc                   	int3
  504a80:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504a84:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  504a88:	3b ca                	cmp    ecx,edx
  504a8a:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  504a8e:	74 16                	je     0x504aa6
  504a90:	56                   	push   esi
  504a91:	8b 31                	mov    esi,DWORD PTR [ecx]
  504a93:	89 30                	mov    DWORD PTR [eax],esi
  504a95:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  504a98:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  504a9b:	83 c1 08             	add    ecx,0x8
  504a9e:	83 c0 08             	add    eax,0x8
  504aa1:	3b ca                	cmp    ecx,edx
  504aa3:	75 ec                	jne    0x504a91
  504aa5:	5e                   	pop    esi
  504aa6:	c3                   	ret
  504aa7:	cc                   	int3
  504aa8:	cc                   	int3
  504aa9:	cc                   	int3
  504aaa:	cc                   	int3
  504aab:	cc                   	int3
  504aac:	cc                   	int3
  504aad:	cc                   	int3
  504aae:	cc                   	int3
  504aaf:	cc                   	int3
  504ab0:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  504ab4:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504ab8:	3b d1                	cmp    edx,ecx
  504aba:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  504abe:	74 17                	je     0x504ad7
  504ac0:	56                   	push   esi
  504ac1:	8b 71 f8             	mov    esi,DWORD PTR [ecx-0x8]
  504ac4:	83 e9 08             	sub    ecx,0x8
  504ac7:	83 e8 08             	sub    eax,0x8
  504aca:	3b ca                	cmp    ecx,edx
  504acc:	89 30                	mov    DWORD PTR [eax],esi
  504ace:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  504ad1:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  504ad4:	75 eb                	jne    0x504ac1
  504ad6:	5e                   	pop    esi
  504ad7:	c3                   	ret
  504ad8:	cc                   	int3
  504ad9:	cc                   	int3
  504ada:	cc                   	int3
  504adb:	cc                   	int3
  504adc:	cc                   	int3
  504add:	cc                   	int3
  504ade:	cc                   	int3
  504adf:	cc                   	int3
  504ae0:	c3                   	ret
  504ae1:	cc                   	int3
  504ae2:	cc                   	int3
  504ae3:	cc                   	int3
  504ae4:	cc                   	int3
  504ae5:	cc                   	int3
  504ae6:	cc                   	int3
  504ae7:	cc                   	int3
  504ae8:	cc                   	int3
  504ae9:	cc                   	int3
  504aea:	cc                   	int3
  504aeb:	cc                   	int3
  504aec:	cc                   	int3
  504aed:	cc                   	int3
  504aee:	cc                   	int3
  504aef:	cc                   	int3
  504af0:	51                   	push   ecx
  504af1:	8b 04 24             	mov    eax,DWORD PTR [esp]
  504af4:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  504af8:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  504afc:	50                   	push   eax
  504afd:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  504b01:	51                   	push   ecx
  504b02:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  504b06:	52                   	push   edx
  504b07:	50                   	push   eax
  504b08:	51                   	push   ecx
  504b09:	e8 02 be ff ff       	call   0x500910
  504b0e:	83 c4 18             	add    esp,0x18
  504b11:	c3                   	ret
  504b12:	cc                   	int3
  504b13:	cc                   	int3
  504b14:	cc                   	int3
  504b15:	cc                   	int3
  504b16:	cc                   	int3
  504b17:	cc                   	int3
  504b18:	cc                   	int3
  504b19:	cc                   	int3
  504b1a:	cc                   	int3
  504b1b:	cc                   	int3
  504b1c:	cc                   	int3
  504b1d:	cc                   	int3
  504b1e:	cc                   	int3
  504b1f:	cc                   	int3
  504b20:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  504b24:	85 c0                	test   eax,eax
  504b26:	76 20                	jbe    0x504b48
  504b28:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  504b2c:	8b d0                	mov    edx,eax
  504b2e:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  504b32:	56                   	push   esi
  504b33:	85 c0                	test   eax,eax
  504b35:	74 0a                	je     0x504b41
  504b37:	8b 31                	mov    esi,DWORD PTR [ecx]
  504b39:	89 30                	mov    DWORD PTR [eax],esi
  504b3b:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  504b3e:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  504b41:	83 c0 08             	add    eax,0x8
  504b44:	4a                   	dec    edx
  504b45:	75 ec                	jne    0x504b33
  504b47:	5e                   	pop    esi
  504b48:	c3                   	ret
  504b49:	cc                   	int3
  504b4a:	cc                   	int3
  504b4b:	cc                   	int3
  504b4c:	cc                   	int3
  504b4d:	cc                   	int3
  504b4e:	cc                   	int3
  504b4f:	cc                   	int3
  504b50:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  504b54:	8d 0c c5 00 00 00 00 	lea    ecx,[eax*8+0x0]
  504b5b:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  504b5f:	01 08                	add    DWORD PTR [eax],ecx
  504b61:	c3                   	ret
  504b62:	cc                   	int3
  504b63:	cc                   	int3
  504b64:	cc                   	int3
  504b65:	cc                   	int3
  504b66:	cc                   	int3
  504b67:	cc                   	int3
  504b68:	cc                   	int3
  504b69:	cc                   	int3
  504b6a:	cc                   	int3
  504b6b:	cc                   	int3
  504b6c:	cc                   	int3
  504b6d:	cc                   	int3
  504b6e:	cc                   	int3
  504b6f:	cc                   	int3
  504b70:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  504b74:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  504b78:	3b ca                	cmp    ecx,edx
  504b7a:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  504b7e:	74 1a                	je     0x504b9a
  504b80:	56                   	push   esi
  504b81:	85 c0                	test   eax,eax
  504b83:	74 0a                	je     0x504b8f
  504b85:	8b 31                	mov    esi,DWORD PTR [ecx]
  504b87:	89 30                	mov    DWORD PTR [eax],esi
  504b89:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  504b8c:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  504b8f:	83 c1 08             	add    ecx,0x8
  504b92:	83 c0 08             	add    eax,0x8
  504b95:	3b ca                	cmp    ecx,edx
  504b97:	75 e8                	jne    0x504b81
  504b99:	5e                   	pop    esi
  504b9a:	c3                   	ret
  504b9b:	cc                   	int3
  504b9c:	cc                   	int3
  504b9d:	cc                   	int3
  504b9e:	cc                   	int3
  504b9f:	cc                   	int3
  504ba0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  504ba4:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  504ba8:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  504bac:	2b ca                	sub    ecx,edx
  504bae:	8b 10                	mov    edx,DWORD PTR [eax]
  504bb0:	c1 f9 03             	sar    ecx,0x3
  504bb3:	03 d1                	add    edx,ecx
  504bb5:	89 10                	mov    DWORD PTR [eax],edx
  504bb7:	c3                   	ret
  504bb8:	cc                   	int3
  504bb9:	cc                   	int3
  504bba:	cc                   	int3
  504bbb:	cc                   	int3
  504bbc:	cc                   	int3
  504bbd:	cc                   	int3
  504bbe:	cc                   	int3
  504bbf:	cc                   	int3
  504bc0:	a1 40 60 91 00       	mov    eax,ds:0x916040
  504bc5:	56                   	push   esi
  504bc6:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  504bca:	3b f0                	cmp    esi,eax
  504bcc:	75 20                	jne    0x504bee
  504bce:	3b 35 40 60 91 00    	cmp    esi,DWORD PTR ds:0x916040
  504bd4:	75 18                	jne    0x504bee
  504bd6:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  504bda:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  504bde:	50                   	push   eax
  504bdf:	e8 9c e2 ff ff       	call   0x502e80
  504be4:	85 c0                	test   eax,eax
  504be6:	74 06                	je     0x504bee
  504be8:	c6 40 53 01          	mov    BYTE PTR [eax+0x53],0x1
  504bec:	5e                   	pop    esi
  504bed:	c3                   	ret
  504bee:	8b c6                	mov    eax,esi
  504bf0:	5e                   	pop    esi
  504bf1:	c3                   	ret
  504bf2:	cc                   	int3
  504bf3:	cc                   	int3
  504bf4:	cc                   	int3
  504bf5:	cc                   	int3
  504bf6:	cc                   	int3
  504bf7:	cc                   	int3
  504bf8:	cc                   	int3
  504bf9:	cc                   	int3
  504bfa:	cc                   	int3
  504bfb:	cc                   	int3
  504bfc:	cc                   	int3
  504bfd:	cc                   	int3
  504bfe:	cc                   	int3
  504bff:	cc                   	int3
  504c00:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  504c04:	57                   	push   edi
  504c05:	8b 7c 24 08          	mov    edi,DWORD PTR [esp+0x8]
  504c09:	39 4f 68             	cmp    DWORD PTR [edi+0x68],ecx
  504c0c:	75 37                	jne    0x504c45
  504c0e:	56                   	push   esi
  504c0f:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  504c13:	56                   	push   esi
  504c14:	e8 67 e2 ff ff       	call   0x502e80
  504c19:	85 c0                	test   eax,eax
  504c1b:	75 23                	jne    0x504c40
  504c1d:	50                   	push   eax
  504c1e:	50                   	push   eax
  504c1f:	56                   	push   esi
  504c20:	e8 db e7 ff ff       	call   0x503400
  504c25:	83 c4 0c             	add    esp,0xc
  504c28:	85 c0                	test   eax,eax
  504c2a:	75 16                	jne    0x504c42
  504c2c:	8b 35 40 60 91 00    	mov    esi,DWORD PTR ds:0x916040
  504c32:	85 f6                	test   esi,esi
  504c34:	75 05                	jne    0x504c3b
  504c36:	e8 e5 80 f5 ff       	call   0x45cd20
  504c3b:	8b c6                	mov    eax,esi
  504c3d:	5e                   	pop    esi
  504c3e:	5f                   	pop    edi
  504c3f:	c3                   	ret
  504c40:	8b c7                	mov    eax,edi
  504c42:	5e                   	pop    esi
  504c43:	5f                   	pop    edi
  504c44:	c3                   	ret
  504c45:	8b c7                	mov    eax,edi
  504c47:	5f                   	pop    edi
  504c48:	c3                   	ret
  504c49:	cc                   	int3
  504c4a:	cc                   	int3
  504c4b:	cc                   	int3
  504c4c:	cc                   	int3
  504c4d:	cc                   	int3
  504c4e:	cc                   	int3
  504c4f:	cc                   	int3
  504c50:	51                   	push   ecx
  504c51:	e8 fa 7f 22 00       	call   0x72cc50
  504c56:	e8 d5 eb ff ff       	call   0x503830
  504c5b:	e8 c0 86 23 00       	call   0x73d320
  504c60:	68 50 96 91 00       	push   0x919650
  504c65:	e8 56 5e 22 00       	call   0x72aac0
  504c6a:	68 c0 96 91 00       	push   0x9196c0
  504c6f:	e8 4c 5e 22 00       	call   0x72aac0
  504c74:	68 50 96 91 00       	push   0x919650
  504c79:	e8 02 09 22 00       	call   0x725580
  504c7e:	68 c0 96 91 00       	push   0x9196c0
  504c83:	e8 f8 08 22 00       	call   0x725580
  504c88:	83 c4 10             	add    esp,0x10
  504c8b:	e8 b0 d9 ff ff       	call   0x502640
  504c90:	a1 9c 96 91 00       	mov    eax,ds:0x91969c
  504c95:	8b 0d a0 96 91 00    	mov    ecx,DWORD PTR ds:0x9196a0
  504c9b:	a3 98 59 91 00       	mov    ds:0x915998,eax
  504ca0:	a1 a4 96 91 00       	mov    eax,ds:0x9196a4
  504ca5:	89 0d 10 51 91 00    	mov    DWORD PTR ds:0x915110,ecx
  504cab:	33 c9                	xor    ecx,ecx
  504cad:	85 c0                	test   eax,eax
  504caf:	89 04 24             	mov    DWORD PTR [esp],eax
  504cb2:	db 04 24             	fild   DWORD PTR [esp]
  504cb5:	a3 70 5f 91 00       	mov    ds:0x915f70,eax
  504cba:	89 0d 9c 96 91 00    	mov    DWORD PTR ds:0x91969c,ecx
  504cc0:	89 0d a0 96 91 00    	mov    DWORD PTR ds:0x9196a0,ecx
  504cc6:	89 0d a4 96 91 00    	mov    DWORD PTR ds:0x9196a4,ecx
  504ccc:	7d 06                	jge    0x504cd4
  504cce:	d8 05 14 12 89 00    	fadd   DWORD PTR ds:0x891214
  504cd4:	d8 0d 74 50 89 00    	fmul   DWORD PTR ds:0x895074
  504cda:	d8 2d 6c 09 89 00    	fsubr  DWORD PTR ds:0x89096c
  504ce0:	d9 15 60 22 8f 00    	fst    DWORD PTR ds:0x8f2260
  504ce6:	d8 1d f0 10 89 00    	fcomp  DWORD PTR ds:0x8910f0
  504cec:	df e0                	fnstsw ax
  504cee:	f6 c4 05             	test   ah,0x5
  504cf1:	7a 0a                	jp     0x504cfd
  504cf3:	c7 05 60 22 8f 00 00 	mov    DWORD PTR ds:0x8f2260,0x3e800000
  504cfa:	00 80 3e 
  504cfd:	59                   	pop    ecx
  504cfe:	c3                   	ret
  504cff:	cc                   	int3
  504d00:	e8 cb e3 ff ff       	call   0x5030d0
  504d05:	e8 66 5d 22 00       	call   0x72aa70
  504d0a:	e8 f1 7a ff ff       	call   0x4fc800
  504d0f:	e8 5c 08 22 00       	call   0x725570
  504d14:	85 c0                	test   eax,eax
  504d16:	74 05                	je     0x504d1d
  504d18:	e9 43 08 22 00       	jmp    0x725560
  504d1d:	c3                   	ret
  504d1e:	cc                   	int3
  504d1f:	cc                   	int3
  504d20:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  504d24:	53                   	push   ebx
  504d25:	56                   	push   esi
  504d26:	33 f6                	xor    esi,esi
  504d28:	85 c0                	test   eax,eax
  504d2a:	8b d9                	mov    ebx,ecx
  504d2c:	7e 3f                	jle    0x504d6d
  504d2e:	55                   	push   ebp
  504d2f:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  504d33:	57                   	push   edi
  504d34:	8b 7c 24 20          	mov    edi,DWORD PTR [esp+0x20]
  504d38:	8b 44 b5 00          	mov    eax,DWORD PTR [ebp+esi*4+0x0]
  504d3c:	85 c0                	test   eax,eax
  504d3e:	74 1b                	je     0x504d5b
  504d40:	50                   	push   eax
  504d41:	8b cb                	mov    ecx,ebx
  504d43:	e8 78 be ff ff       	call   0x500bc0
  504d48:	85 c0                	test   eax,eax
  504d4a:	74 0f                	je     0x504d5b
  504d4c:	8b 40 14             	mov    eax,DWORD PTR [eax+0x14]
  504d4f:	85 c0                	test   eax,eax
  504d51:	74 08                	je     0x504d5b
  504d53:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  504d57:	89 04 b9             	mov    DWORD PTR [ecx+edi*4],eax
  504d5a:	47                   	inc    edi
  504d5b:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  504d5f:	46                   	inc    esi
  504d60:	3b f0                	cmp    esi,eax
  504d62:	7c d4                	jl     0x504d38
  504d64:	8b c7                	mov    eax,edi
  504d66:	5f                   	pop    edi
  504d67:	5d                   	pop    ebp
  504d68:	5e                   	pop    esi
  504d69:	5b                   	pop    ebx
  504d6a:	c2 10 00             	ret    0x10
  504d6d:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  504d71:	5e                   	pop    esi
  504d72:	5b                   	pop    ebx
  504d73:	c2 10 00             	ret    0x10
  504d76:	cc                   	int3
  504d77:	cc                   	int3
  504d78:	cc                   	int3
  504d79:	cc                   	int3
  504d7a:	cc                   	int3
  504d7b:	cc                   	int3
  504d7c:	cc                   	int3
  504d7d:	cc                   	int3
  504d7e:	cc                   	int3
  504d7f:	cc                   	int3
  504d80:	81 ec 1c 01 00 00    	sub    esp,0x11c
  504d86:	33 c0                	xor    eax,eax
  504d88:	89 44 24 08          	mov    DWORD PTR [esp+0x8],eax
  504d8c:	53                   	push   ebx
  504d8d:	8b 9c 24 2c 01 00 00 	mov    ebx,DWORD PTR [esp+0x12c]
  504d94:	8b 4b 08             	mov    ecx,DWORD PTR [ebx+0x8]
  504d97:	8b 53 1c             	mov    edx,DWORD PTR [ebx+0x1c]
  504d9a:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  504d9e:	55                   	push   ebp
  504d9f:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  504da3:	56                   	push   esi
  504da4:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  504da8:	57                   	push   edi
  504da9:	8b 7b 10             	mov    edi,DWORD PTR [ebx+0x10]
  504dac:	8d 44 24 18          	lea    eax,[esp+0x18]
  504db0:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  504db4:	8b 8c 24 30 01 00 00 	mov    ecx,DWORD PTR [esp+0x130]
  504dbb:	50                   	push   eax
  504dbc:	89 7c 24 18          	mov    DWORD PTR [esp+0x18],edi
  504dc0:	89 54 24 20          	mov    DWORD PTR [esp+0x20],edx
  504dc4:	ff 51 0c             	call   DWORD PTR [ecx+0xc]
  504dc7:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  504dca:	52                   	push   edx
  504dcb:	8d 44 24 34          	lea    eax,[esp+0x34]
  504dcf:	68 18 9e 89 00       	push   0x899e18
  504dd4:	50                   	push   eax
  504dd5:	e8 e6 f9 f5 ff       	call   0x4647c0
  504dda:	66 8b 43 0c          	mov    ax,WORD PTR [ebx+0xc]
  504dde:	8b 74 24 30          	mov    esi,DWORD PTR [esp+0x30]
  504de2:	8b 6c 24 34          	mov    ebp,DWORD PTR [esp+0x34]
  504de6:	83 c4 10             	add    esp,0x10
  504de9:	66 85 c0             	test   ax,ax
  504dec:	89 74 24 28          	mov    DWORD PTR [esp+0x28],esi
  504df0:	89 6b 18             	mov    DWORD PTR [ebx+0x18],ebp
  504df3:	c7 44 24 10 00 20 00 	mov    DWORD PTR [esp+0x10],0x2000
  504dfa:	00 
  504dfb:	74 22                	je     0x504e1f
  504dfd:	0f bf c8             	movsx  ecx,ax
  504e00:	51                   	push   ecx
  504e01:	e8 7a f2 f5 ff       	call   0x464080
  504e06:	83 c4 04             	add    esp,0x4
  504e09:	3b c5                	cmp    eax,ebp
  504e0b:	7e 12                	jle    0x504e1f
  504e0d:	33 d2                	xor    edx,edx
  504e0f:	8a 53 0c             	mov    dl,BYTE PTR [ebx+0xc]
  504e12:	83 e2 0f             	and    edx,0xf
  504e15:	81 ca 40 20 00 00    	or     edx,0x2040
  504e1b:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  504e1f:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  504e23:	50                   	push   eax
  504e24:	55                   	push   ebp
  504e25:	e8 46 0c f6 ff       	call   0x465a70
  504e2a:	8b 53 1c             	mov    edx,DWORD PTR [ebx+0x1c]
  504e2d:	8d 0c 2e             	lea    ecx,[esi+ebp*1]
  504e30:	83 c4 08             	add    esp,0x8
  504e33:	3b 0f                	cmp    ecx,DWORD PTR [edi]
  504e35:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  504e39:	7f 25                	jg     0x504e60
  504e3b:	8b cd                	mov    ecx,ebp
  504e3d:	8b f8                	mov    edi,eax
  504e3f:	8b c1                	mov    eax,ecx
  504e41:	c1 e9 02             	shr    ecx,0x2
  504e44:	03 f2                	add    esi,edx
  504e46:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  504e48:	8b c8                	mov    ecx,eax
  504e4a:	83 e1 03             	and    ecx,0x3
  504e4d:	f3 a4                	rep movs BYTE PTR es:[edi],BYTE PTR ds:[esi]
  504e4f:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  504e53:	8b 74 24 28          	mov    esi,DWORD PTR [esp+0x28]
  504e57:	c7 41 04 01 00 00 00 	mov    DWORD PTR [ecx+0x4],0x1
  504e5e:	8b f9                	mov    edi,ecx
  504e60:	52                   	push   edx
  504e61:	e8 8a 07 f6 ff       	call   0x4655f0
  504e66:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  504e6a:	89 43 1c             	mov    DWORD PTR [ebx+0x1c],eax
  504e6d:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  504e70:	83 c4 04             	add    esp,0x4
  504e73:	85 c9                	test   ecx,ecx
  504e75:	75 1f                	jne    0x504e96
  504e77:	8b 94 24 30 01 00 00 	mov    edx,DWORD PTR [esp+0x130]
  504e7e:	8b 4b 08             	mov    ecx,DWORD PTR [ebx+0x8]
  504e81:	6a 00                	push   0x0
  504e83:	53                   	push   ebx
  504e84:	52                   	push   edx
  504e85:	68 f0 11 50 00       	push   0x5011f0
  504e8a:	55                   	push   ebp
  504e8b:	56                   	push   esi
  504e8c:	51                   	push   ecx
  504e8d:	50                   	push   eax
  504e8e:	e8 7d c1 15 00       	call   0x661010
  504e93:	83 c4 20             	add    esp,0x20
  504e96:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  504e99:	85 c0                	test   eax,eax
  504e9b:	74 13                	je     0x504eb0
  504e9d:	8b 94 24 30 01 00 00 	mov    edx,DWORD PTR [esp+0x130]
  504ea4:	53                   	push   ebx
  504ea5:	6a 00                	push   0x0
  504ea7:	52                   	push   edx
  504ea8:	e8 43 c3 ff ff       	call   0x5011f0
  504ead:	83 c4 0c             	add    esp,0xc
  504eb0:	5f                   	pop    edi
  504eb1:	5e                   	pop    esi
  504eb2:	5d                   	pop    ebp
  504eb3:	5b                   	pop    ebx
  504eb4:	81 c4 1c 01 00 00    	add    esp,0x11c
  504eba:	c3                   	ret
  504ebb:	cc                   	int3
  504ebc:	cc                   	int3
  504ebd:	cc                   	int3
  504ebe:	cc                   	int3
  504ebf:	cc                   	int3
  504ec0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  504ec5:	56                   	push   esi
  504ec6:	8b f1                	mov    esi,ecx
  504ec8:	74 0f                	je     0x504ed9
  504eca:	a1 b0 5f 91 00       	mov    eax,ds:0x915fb0
  504ecf:	56                   	push   esi
  504ed0:	50                   	push   eax
  504ed1:	e8 ca ed f5 ff       	call   0x463ca0
  504ed6:	83 c4 08             	add    esp,0x8
  504ed9:	8b c6                	mov    eax,esi
  504edb:	5e                   	pop    esi
  504edc:	c2 04 00             	ret    0x4
  504edf:	cc                   	int3
  504ee0:	56                   	push   esi
  504ee1:	8b f1                	mov    esi,ecx
  504ee3:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  504ee6:	85 c0                	test   eax,eax
  504ee8:	74 16                	je     0x504f00
  504eea:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  504eee:	51                   	push   ecx
  504eef:	50                   	push   eax
  504ef0:	e8 fb c9 ff ff       	call   0x5018f0
  504ef5:	83 c4 08             	add    esp,0x8
  504ef8:	50                   	push   eax
  504ef9:	8b ce                	mov    ecx,esi
  504efb:	e8 c0 c5 ff ff       	call   0x5014c0
  504f00:	5e                   	pop    esi
  504f01:	c2 04 00             	ret    0x4
  504f04:	cc                   	int3
  504f05:	cc                   	int3
  504f06:	cc                   	int3
  504f07:	cc                   	int3
  504f08:	cc                   	int3
  504f09:	cc                   	int3
  504f0a:	cc                   	int3
  504f0b:	cc                   	int3
  504f0c:	cc                   	int3
  504f0d:	cc                   	int3
  504f0e:	cc                   	int3
  504f0f:	cc                   	int3
  504f10:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  504f13:	85 c0                	test   eax,eax
  504f15:	75 03                	jne    0x504f1a
  504f17:	c2 08 00             	ret    0x8
  504f1a:	56                   	push   esi
  504f1b:	57                   	push   edi
  504f1c:	8b 78 2c             	mov    edi,DWORD PTR [eax+0x2c]
  504f1f:	0f be 40 19          	movsx  eax,BYTE PTR [eax+0x19]
  504f23:	33 f6                	xor    esi,esi
  504f25:	85 c0                	test   eax,eax
  504f27:	7e 11                	jle    0x504f3a
  504f29:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  504f2d:	8d 49 00             	lea    ecx,[ecx+0x0]
  504f30:	39 0c f7             	cmp    DWORD PTR [edi+esi*8],ecx
  504f33:	74 0c                	je     0x504f41
  504f35:	46                   	inc    esi
  504f36:	3b f0                	cmp    esi,eax
  504f38:	7c f6                	jl     0x504f30
  504f3a:	5f                   	pop    edi
  504f3b:	33 c0                	xor    eax,eax
  504f3d:	5e                   	pop    esi
  504f3e:	c2 08 00             	ret    0x8
  504f41:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  504f45:	6a 00                	push   0x0
  504f47:	6a 01                	push   0x1
  504f49:	50                   	push   eax
  504f4a:	89 04 f7             	mov    DWORD PTR [edi+esi*8],eax
  504f4d:	e8 ae e4 ff ff       	call   0x503400
  504f52:	83 c4 0c             	add    esp,0xc
  504f55:	89 44 f7 04          	mov    DWORD PTR [edi+esi*8+0x4],eax
  504f59:	5f                   	pop    edi
  504f5a:	b8 01 00 00 00       	mov    eax,0x1
  504f5f:	5e                   	pop    esi
  504f60:	c2 08 00             	ret    0x8
  504f63:	cc                   	int3
  504f64:	cc                   	int3
  504f65:	cc                   	int3
  504f66:	cc                   	int3
  504f67:	cc                   	int3
  504f68:	cc                   	int3
  504f69:	cc                   	int3
  504f6a:	cc                   	int3
  504f6b:	cc                   	int3
  504f6c:	cc                   	int3
  504f6d:	cc                   	int3
  504f6e:	cc                   	int3
  504f6f:	cc                   	int3
  504f70:	83 ec 0c             	sub    esp,0xc
  504f73:	53                   	push   ebx
  504f74:	8b 59 14             	mov    ebx,DWORD PTR [ecx+0x14]
  504f77:	55                   	push   ebp
  504f78:	8b 69 0c             	mov    ebp,DWORD PTR [ecx+0xc]
  504f7b:	0f be 45 19          	movsx  eax,BYTE PTR [ebp+0x19]
  504f7f:	56                   	push   esi
  504f80:	8b 71 10             	mov    esi,DWORD PTR [ecx+0x10]
  504f83:	85 f6                	test   esi,esi
  504f85:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  504f89:	89 6c 24 0c          	mov    DWORD PTR [esp+0xc],ebp
  504f8d:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  504f91:	0f 84 a6 00 00 00    	je     0x50503d
  504f97:	85 db                	test   ebx,ebx
  504f99:	0f 84 9e 00 00 00    	je     0x50503d
  504f9f:	57                   	push   edi
  504fa0:	33 ff                	xor    edi,edi
  504fa2:	85 db                	test   ebx,ebx
  504fa4:	7e 34                	jle    0x504fda
  504fa6:	83 c6 08             	add    esi,0x8
  504fa9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  504fb0:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  504fb4:	c7 04 b9 00 00 00 00 	mov    DWORD PTR [ecx+edi*4],0x0
  504fbb:	83 3e ff             	cmp    DWORD PTR [esi],0xffffffff
  504fbe:	75 12                	jne    0x504fd2
  504fc0:	8b 56 fc             	mov    edx,DWORD PTR [esi-0x4]
  504fc3:	6a 00                	push   0x0
  504fc5:	6a 01                	push   0x1
  504fc7:	52                   	push   edx
  504fc8:	e8 33 e4 ff ff       	call   0x503400
  504fcd:	83 c4 0c             	add    esp,0xc
  504fd0:	89 06                	mov    DWORD PTR [esi],eax
  504fd2:	83 c6 0c             	add    esi,0xc
  504fd5:	47                   	inc    edi
  504fd6:	3b fb                	cmp    edi,ebx
  504fd8:	7c d6                	jl     0x504fb0
  504fda:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  504fde:	33 f6                	xor    esi,esi
  504fe0:	85 c0                	test   eax,eax
  504fe2:	7e 58                	jle    0x50503c
  504fe4:	8b 45 2c             	mov    eax,DWORD PTR [ebp+0x2c]
  504fe7:	8b 14 f0             	mov    edx,DWORD PTR [eax+esi*8]
  504fea:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  504fee:	33 c9                	xor    ecx,ecx
  504ff0:	85 db                	test   ebx,ebx
  504ff2:	7e 3f                	jle    0x505033
  504ff4:	8b 78 04             	mov    edi,DWORD PTR [eax+0x4]
  504ff7:	85 ff                	test   edi,edi
  504ff9:	74 04                	je     0x504fff
  504ffb:	39 10                	cmp    DWORD PTR [eax],edx
  504ffd:	74 0a                	je     0x505009
  504fff:	83 c0 0c             	add    eax,0xc
  505002:	41                   	inc    ecx
  505003:	3b cb                	cmp    ecx,ebx
  505005:	7c ed                	jl     0x504ff4
  505007:	eb 2a                	jmp    0x505033
  505009:	8b 55 2c             	mov    edx,DWORD PTR [ebp+0x2c]
  50500c:	8b 7c f2 04          	mov    edi,DWORD PTR [edx+esi*8+0x4]
  505010:	8b 68 08             	mov    ebp,DWORD PTR [eax+0x8]
  505013:	8d 54 f2 04          	lea    edx,[edx+esi*8+0x4]
  505017:	89 2a                	mov    DWORD PTR [edx],ebp
  505019:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  50501d:	8b 52 2c             	mov    edx,DWORD PTR [edx+0x2c]
  505020:	8b 6c 24 20          	mov    ebp,DWORD PTR [esp+0x20]
  505024:	8d 54 f2 04          	lea    edx,[edx+esi*8+0x4]
  505028:	89 54 8d 00          	mov    DWORD PTR [ebp+ecx*4+0x0],edx
  50502c:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  505030:	89 78 08             	mov    DWORD PTR [eax+0x8],edi
  505033:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  505037:	46                   	inc    esi
  505038:	3b f0                	cmp    esi,eax
  50503a:	7c a8                	jl     0x504fe4
  50503c:	5f                   	pop    edi
  50503d:	5e                   	pop    esi
  50503e:	5d                   	pop    ebp
  50503f:	5b                   	pop    ebx
  505040:	83 c4 0c             	add    esp,0xc
  505043:	c2 04 00             	ret    0x4
  505046:	cc                   	int3
  505047:	cc                   	int3
  505048:	cc                   	int3
  505049:	cc                   	int3
  50504a:	cc                   	int3
  50504b:	cc                   	int3
  50504c:	cc                   	int3
  50504d:	cc                   	int3
  50504e:	cc                   	int3
  50504f:	cc                   	int3
  505050:	a1 60 58 92 00       	mov    eax,ds:0x925860
  505055:	85 c0                	test   eax,eax
  505057:	56                   	push   esi
  505058:	74 4a                	je     0x5050a4
  50505a:	8b 0d d0 75 91 00    	mov    ecx,DWORD PTR ds:0x9175d0
  505060:	81 f9 d0 75 91 00    	cmp    ecx,0x9175d0
  505066:	0f 84 1b 01 00 00    	je     0x505187
  50506c:	8d 64 24 00          	lea    esp,[esp+0x0]
  505070:	8b 01                	mov    eax,DWORD PTR [ecx]
  505072:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  505075:	89 06                	mov    DWORD PTR [esi],eax
  505077:	8d 51 04             	lea    edx,[ecx+0x4]
  50507a:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50507d:	8b 41 0c             	mov    eax,DWORD PTR [ecx+0xc]
  505080:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [eax+0x8c]
  505086:	05 88 00 00 00       	add    eax,0x88
  50508b:	89 0e                	mov    DWORD PTR [esi],ecx
  50508d:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  505090:	89 32                	mov    DWORD PTR [edx],esi
  505092:	89 01                	mov    DWORD PTR [ecx],eax
  505094:	8b 0d d0 75 91 00    	mov    ecx,DWORD PTR ds:0x9175d0
  50509a:	81 f9 d0 75 91 00    	cmp    ecx,0x9175d0
  5050a0:	75 ce                	jne    0x505070
  5050a2:	5e                   	pop    esi
  5050a3:	c3                   	ret
  5050a4:	55                   	push   ebp
  5050a5:	e8 96 7d f5 ff       	call   0x45ce40
  5050aa:	8b 35 00 74 91 00    	mov    esi,DWORD PTR ds:0x917400
  5050b0:	81 fe 00 74 91 00    	cmp    esi,0x917400
  5050b6:	8b e8                	mov    ebp,eax
  5050b8:	74 71                	je     0x50512b
  5050ba:	53                   	push   ebx
  5050bb:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  5050bf:	57                   	push   edi
  5050c0:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  5050c3:	85 c0                	test   eax,eax
  5050c5:	8b 3e                	mov    edi,DWORD PTR [esi]
  5050c7:	74 56                	je     0x50511f
  5050c9:	53                   	push   ebx
  5050ca:	50                   	push   eax
  5050cb:	e8 20 c8 ff ff       	call   0x5018f0
  5050d0:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  5050d3:	83 c4 08             	add    esp,0x8
  5050d6:	85 c9                	test   ecx,ecx
  5050d8:	74 45                	je     0x50511f
  5050da:	3b 46 0c             	cmp    eax,DWORD PTR [esi+0xc]
  5050dd:	74 40                	je     0x50511f
  5050df:	85 c0                	test   eax,eax
  5050e1:	8b 0e                	mov    ecx,DWORD PTR [esi]
  5050e3:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  5050e6:	89 0a                	mov    DWORD PTR [edx],ecx
  5050e8:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5050eb:	74 18                	je     0x505105
  5050ed:	8b 90 8c 00 00 00    	mov    edx,DWORD PTR [eax+0x8c]
  5050f3:	8d 88 88 00 00 00    	lea    ecx,[eax+0x88]
  5050f9:	89 32                	mov    DWORD PTR [edx],esi
  5050fb:	89 71 04             	mov    DWORD PTR [ecx+0x4],esi
  5050fe:	89 56 04             	mov    DWORD PTR [esi+0x4],edx
  505101:	89 0e                	mov    DWORD PTR [esi],ecx
  505103:	eb 17                	jmp    0x50511c
  505105:	8b 0d 04 74 91 00    	mov    ecx,DWORD PTR ds:0x917404
  50510b:	89 31                	mov    DWORD PTR [ecx],esi
  50510d:	89 35 04 74 91 00    	mov    DWORD PTR ds:0x917404,esi
  505113:	89 4e 04             	mov    DWORD PTR [esi+0x4],ecx
  505116:	c7 06 00 74 91 00    	mov    DWORD PTR [esi],0x917400
  50511c:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  50511f:	81 ff 00 74 91 00    	cmp    edi,0x917400
  505125:	8b f7                	mov    esi,edi
  505127:	75 97                	jne    0x5050c0
  505129:	5f                   	pop    edi
  50512a:	5b                   	pop    ebx
  50512b:	e8 10 7d f5 ff       	call   0x45ce40
  505130:	50                   	push   eax
  505131:	55                   	push   ebp
  505132:	e8 39 7d f5 ff       	call   0x45ce70
  505137:	d9 05 bc 5f 91 00    	fld    DWORD PTR ds:0x915fbc
  50513d:	d8 d9                	fcomp  st(1)
  50513f:	83 c4 08             	add    esp,0x8
  505142:	5d                   	pop    ebp
  505143:	df e0                	fnstsw ax
  505145:	f6 c4 41             	test   ah,0x41
  505148:	75 08                	jne    0x505152
  50514a:	d9 05 bc 5f 91 00    	fld    DWORD PTR ds:0x915fbc
  505150:	eb 02                	jmp    0x505154
  505152:	d9 c0                	fld    st(0)
  505154:	a1 d0 5f 91 00       	mov    eax,ds:0x915fd0
  505159:	d9 1d bc 5f 91 00    	fstp   DWORD PTR ds:0x915fbc
  50515f:	d9 05 c4 5f 91 00    	fld    DWORD PTR ds:0x915fc4
  505165:	40                   	inc    eax
  505166:	d8 c1                	fadd   st,st(1)
  505168:	a3 d0 5f 91 00       	mov    ds:0x915fd0,eax
  50516d:	d9 1d c4 5f 91 00    	fstp   DWORD PTR ds:0x915fc4
  505173:	dd d8                	fstp   st(0)
  505175:	d9 05 c8 5f 91 00    	fld    DWORD PTR ds:0x915fc8
  50517b:	d8 05 c4 5f 91 00    	fadd   DWORD PTR ds:0x915fc4
  505181:	d9 1d cc 5f 91 00    	fstp   DWORD PTR ds:0x915fcc
  505187:	5e                   	pop    esi
  505188:	c3                   	ret
  505189:	cc                   	int3
  50518a:	cc                   	int3
  50518b:	cc                   	int3
  50518c:	cc                   	int3
  50518d:	cc                   	int3
  50518e:	cc                   	int3
  50518f:	cc                   	int3
  505190:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  505194:	56                   	push   esi
  505195:	50                   	push   eax
  505196:	8b f1                	mov    esi,ecx
  505198:	e8 83 d6 ff ff       	call   0x502820
  50519d:	83 c4 04             	add    esp,0x4
  5051a0:	85 c0                	test   eax,eax
  5051a2:	74 1c                	je     0x5051c0
  5051a4:	0f be 56 1a          	movsx  edx,BYTE PTR [esi+0x1a]
  5051a8:	85 d2                	test   edx,edx
  5051aa:	8b 4e 3c             	mov    ecx,DWORD PTR [esi+0x3c]
  5051ad:	7e 11                	jle    0x5051c0
  5051af:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  5051b3:	39 31                	cmp    DWORD PTR [ecx],esi
  5051b5:	75 03                	jne    0x5051ba
  5051b7:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5051ba:	83 c1 08             	add    ecx,0x8
  5051bd:	4a                   	dec    edx
  5051be:	75 f3                	jne    0x5051b3
  5051c0:	5e                   	pop    esi
  5051c1:	c2 08 00             	ret    0x8
  5051c4:	cc                   	int3
  5051c5:	cc                   	int3
  5051c6:	cc                   	int3
  5051c7:	cc                   	int3
  5051c8:	cc                   	int3
  5051c9:	cc                   	int3
  5051ca:	cc                   	int3
  5051cb:	cc                   	int3
  5051cc:	cc                   	int3
  5051cd:	cc                   	int3
  5051ce:	cc                   	int3
  5051cf:	cc                   	int3
  5051d0:	a1 60 58 92 00       	mov    eax,ds:0x925860
  5051d5:	85 c0                	test   eax,eax
  5051d7:	53                   	push   ebx
  5051d8:	8b d9                	mov    ebx,ecx
  5051da:	75 2f                	jne    0x50520b
  5051dc:	8a 43 19             	mov    al,BYTE PTR [ebx+0x19]
  5051df:	56                   	push   esi
  5051e0:	33 f6                	xor    esi,esi
  5051e2:	84 c0                	test   al,al
  5051e4:	7e 24                	jle    0x50520a
  5051e6:	57                   	push   edi
  5051e7:	8b 43 2c             	mov    eax,DWORD PTR [ebx+0x2c]
  5051ea:	8b 0c f0             	mov    ecx,DWORD PTR [eax+esi*8]
  5051ed:	8d 3c f0             	lea    edi,[eax+esi*8]
  5051f0:	6a 00                	push   0x0
  5051f2:	6a 01                	push   0x1
  5051f4:	51                   	push   ecx
  5051f5:	e8 06 e2 ff ff       	call   0x503400
  5051fa:	89 47 04             	mov    DWORD PTR [edi+0x4],eax
  5051fd:	0f be 53 19          	movsx  edx,BYTE PTR [ebx+0x19]
  505201:	83 c4 0c             	add    esp,0xc
  505204:	46                   	inc    esi
  505205:	3b f2                	cmp    esi,edx
  505207:	7c de                	jl     0x5051e7
  505209:	5f                   	pop    edi
  50520a:	5e                   	pop    esi
  50520b:	5b                   	pop    ebx
  50520c:	c3                   	ret
  50520d:	cc                   	int3
  50520e:	cc                   	int3
  50520f:	cc                   	int3
  505210:	0f be 41 1a          	movsx  eax,BYTE PTR [ecx+0x1a]
  505214:	85 c0                	test   eax,eax
  505216:	56                   	push   esi
  505217:	8b 71 3c             	mov    esi,DWORD PTR [ecx+0x3c]
  50521a:	7e 19                	jle    0x505235
  50521c:	57                   	push   edi
  50521d:	8b f8                	mov    edi,eax
  50521f:	90                   	nop
  505220:	8b 06                	mov    eax,DWORD PTR [esi]
  505222:	50                   	push   eax
  505223:	e8 f8 d5 ff ff       	call   0x502820
  505228:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50522b:	83 c4 04             	add    esp,0x4
  50522e:	83 c6 08             	add    esi,0x8
  505231:	4f                   	dec    edi
  505232:	75 ec                	jne    0x505220
  505234:	5f                   	pop    edi
  505235:	5e                   	pop    esi
  505236:	c3                   	ret
  505237:	cc                   	int3
  505238:	cc                   	int3
  505239:	cc                   	int3
  50523a:	cc                   	int3
  50523b:	cc                   	int3
  50523c:	cc                   	int3
  50523d:	cc                   	int3
  50523e:	cc                   	int3
  50523f:	cc                   	int3
  505240:	51                   	push   ecx
  505241:	53                   	push   ebx
  505242:	8b d9                	mov    ebx,ecx
  505244:	8a 4b 19             	mov    cl,BYTE PTR [ebx+0x19]
  505247:	55                   	push   ebp
  505248:	32 c0                	xor    al,al
  50524a:	33 ed                	xor    ebp,ebp
  50524c:	84 c9                	test   cl,cl
  50524e:	88 44 24 0b          	mov    BYTE PTR [esp+0xb],al
  505252:	7e 4e                	jle    0x5052a2
  505254:	56                   	push   esi
  505255:	57                   	push   edi
  505256:	8b 43 2c             	mov    eax,DWORD PTR [ebx+0x2c]
  505259:	8b 7c e8 04          	mov    edi,DWORD PTR [eax+ebp*8+0x4]
  50525d:	8d 34 e8             	lea    esi,[eax+ebp*8]
  505260:	3b 3d 40 60 91 00    	cmp    edi,DWORD PTR ds:0x916040
  505266:	75 1e                	jne    0x505286
  505268:	3b 3d 40 60 91 00    	cmp    edi,DWORD PTR ds:0x916040
  50526e:	75 16                	jne    0x505286
  505270:	8b 0e                	mov    ecx,DWORD PTR [esi]
  505272:	51                   	push   ecx
  505273:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  505277:	e8 04 dc ff ff       	call   0x502e80
  50527c:	85 c0                	test   eax,eax
  50527e:	74 06                	je     0x505286
  505280:	c6 40 53 01          	mov    BYTE PTR [eax+0x53],0x1
  505284:	8b f8                	mov    edi,eax
  505286:	3b 7e 04             	cmp    edi,DWORD PTR [esi+0x4]
  505289:	74 08                	je     0x505293
  50528b:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50528e:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  505293:	0f be 53 19          	movsx  edx,BYTE PTR [ebx+0x19]
  505297:	45                   	inc    ebp
  505298:	3b ea                	cmp    ebp,edx
  50529a:	7c ba                	jl     0x505256
  50529c:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  5052a0:	5f                   	pop    edi
  5052a1:	5e                   	pop    esi
  5052a2:	5d                   	pop    ebp
  5052a3:	5b                   	pop    ebx
  5052a4:	59                   	pop    ecx
  5052a5:	c2 04 00             	ret    0x4
  5052a8:	cc                   	int3
  5052a9:	cc                   	int3
  5052aa:	cc                   	int3
  5052ab:	cc                   	int3
  5052ac:	cc                   	int3
  5052ad:	cc                   	int3
  5052ae:	cc                   	int3
  5052af:	cc                   	int3
  5052b0:	83 ec 08             	sub    esp,0x8
  5052b3:	8a 51 19             	mov    dl,BYTE PTR [ecx+0x19]
  5052b6:	53                   	push   ebx
  5052b7:	32 c0                	xor    al,al
  5052b9:	33 db                	xor    ebx,ebx
  5052bb:	84 d2                	test   dl,dl
  5052bd:	89 4c 24 08          	mov    DWORD PTR [esp+0x8],ecx
  5052c1:	88 44 24 07          	mov    BYTE PTR [esp+0x7],al
  5052c5:	7e 70                	jle    0x505337
  5052c7:	55                   	push   ebp
  5052c8:	56                   	push   esi
  5052c9:	57                   	push   edi
  5052ca:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5052d0:	8b 41 2c             	mov    eax,DWORD PTR [ecx+0x2c]
  5052d3:	8b 7c d8 04          	mov    edi,DWORD PTR [eax+ebx*8+0x4]
  5052d7:	8b 57 68             	mov    edx,DWORD PTR [edi+0x68]
  5052da:	8b 2c d8             	mov    ebp,DWORD PTR [eax+ebx*8]
  5052dd:	8d 34 d8             	lea    esi,[eax+ebx*8]
  5052e0:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  5052e4:	3b d0                	cmp    edx,eax
  5052e6:	75 32                	jne    0x50531a
  5052e8:	55                   	push   ebp
  5052e9:	8b c8                	mov    ecx,eax
  5052eb:	e8 90 db ff ff       	call   0x502e80
  5052f0:	85 c0                	test   eax,eax
  5052f2:	75 22                	jne    0x505316
  5052f4:	50                   	push   eax
  5052f5:	50                   	push   eax
  5052f6:	55                   	push   ebp
  5052f7:	e8 04 e1 ff ff       	call   0x503400
  5052fc:	83 c4 0c             	add    esp,0xc
  5052ff:	85 c0                	test   eax,eax
  505301:	74 04                	je     0x505307
  505303:	8b f8                	mov    edi,eax
  505305:	eb 0f                	jmp    0x505316
  505307:	8b 3d 40 60 91 00    	mov    edi,DWORD PTR ds:0x916040
  50530d:	85 ff                	test   edi,edi
  50530f:	75 05                	jne    0x505316
  505311:	e8 0a 7a f5 ff       	call   0x45cd20
  505316:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  50531a:	3b 7e 04             	cmp    edi,DWORD PTR [esi+0x4]
  50531d:	74 08                	je     0x505327
  50531f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  505322:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  505327:	0f be 51 19          	movsx  edx,BYTE PTR [ecx+0x19]
  50532b:	43                   	inc    ebx
  50532c:	3b da                	cmp    ebx,edx
  50532e:	7c a0                	jl     0x5052d0
  505330:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  505334:	5f                   	pop    edi
  505335:	5e                   	pop    esi
  505336:	5d                   	pop    ebp
  505337:	5b                   	pop    ebx
  505338:	83 c4 08             	add    esp,0x8
  50533b:	c2 04 00             	ret    0x4
  50533e:	cc                   	int3
  50533f:	cc                   	int3
  505340:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  505344:	6a 00                	push   0x0
  505346:	50                   	push   eax
  505347:	e8 a4 c5 ff ff       	call   0x5018f0
  50534c:	83 c4 08             	add    esp,0x8
  50534f:	c3                   	ret
  505350:	56                   	push   esi
  505351:	33 f6                	xor    esi,esi
  505353:	8b 86 34 24 8f 00    	mov    eax,DWORD PTR [esi+0x8f2434]
  505359:	6a 00                	push   0x0
  50535b:	6a 00                	push   0x0
  50535d:	50                   	push   eax
  50535e:	e8 9d e0 ff ff       	call   0x503400
  505363:	89 86 14 51 91 00    	mov    DWORD PTR [esi+0x915114],eax
  505369:	83 c6 04             	add    esi,0x4
  50536c:	83 c4 0c             	add    esp,0xc
  50536f:	83 fe 0c             	cmp    esi,0xc
  505372:	72 df                	jb     0x505353
  505374:	5e                   	pop    esi
  505375:	c3                   	ret
  505376:	cc                   	int3
  505377:	cc                   	int3
  505378:	cc                   	int3
  505379:	cc                   	int3
  50537a:	cc                   	int3
  50537b:	cc                   	int3
  50537c:	cc                   	int3
  50537d:	cc                   	int3
  50537e:	cc                   	int3
  50537f:	cc                   	int3
  505380:	55                   	push   ebp
  505381:	8b ec                	mov    ebp,esp
  505383:	83 e4 f0             	and    esp,0xfffffff0
  505386:	81 ec 64 03 00 00    	sub    esp,0x364
  50538c:	a1 18 29 8f 00       	mov    eax,ds:0x8f2918
  505391:	85 c0                	test   eax,eax
  505393:	53                   	push   ebx
  505394:	56                   	push   esi
  505395:	57                   	push   edi
  505396:	0f 84 83 04 00 00    	je     0x50581f
  50539c:	83 7d 1c 02          	cmp    DWORD PTR [ebp+0x1c],0x2
  5053a0:	75 34                	jne    0x5053d6
  5053a2:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  5053a5:	8b 40 68             	mov    eax,DWORD PTR [eax+0x68]
  5053a8:	85 c0                	test   eax,eax
  5053aa:	74 08                	je     0x5053b4
  5053ac:	d9 80 a0 36 00 00    	fld    DWORD PTR [eax+0x36a0]
  5053b2:	eb 06                	jmp    0x5053ba
  5053b4:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  5053ba:	d9 05 f4 23 8f 00    	fld    DWORD PTR ds:0x8f23f4
  5053c0:	d8 25 f0 23 8f 00    	fsub   DWORD PTR ds:0x8f23f0
  5053c6:	d8 c9                	fmul   st,st(1)
  5053c8:	d8 05 f0 23 8f 00    	fadd   DWORD PTR ds:0x8f23f0
  5053ce:	d9 1d ec 23 8f 00    	fstp   DWORD PTR ds:0x8f23ec
  5053d4:	dd d8                	fstp   st(0)
  5053d6:	8b 5d 0c             	mov    ebx,DWORD PTR [ebp+0xc]
  5053d9:	85 db                	test   ebx,ebx
  5053db:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  5053de:	8b 71 40             	mov    esi,DWORD PTR [ecx+0x40]
  5053e1:	0f 84 38 04 00 00    	je     0x50581f
  5053e7:	8b 4d 10             	mov    ecx,DWORD PTR [ebp+0x10]
  5053ea:	85 c9                	test   ecx,ecx
  5053ec:	0f 84 2d 04 00 00    	je     0x50581f
  5053f2:	85 f6                	test   esi,esi
  5053f4:	0f 84 25 04 00 00    	je     0x50581f
  5053fa:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  505400:	0f be 43 2d          	movsx  eax,BYTE PTR [ebx+0x2d]
  505404:	d9 45 20             	fld    DWORD PTR [ebp+0x20]
  505407:	0f be 53 2c          	movsx  edx,BYTE PTR [ebx+0x2c]
  50540b:	da e9                	fucompp
  50540d:	89 44 24 7c          	mov    DWORD PTR [esp+0x7c],eax
  505411:	89 54 24 30          	mov    DWORD PTR [esp+0x30],edx
  505415:	df e0                	fnstsw ax
  505417:	f6 c4 44             	test   ah,0x44
  50541a:	7b 38                	jnp    0x505454
  50541c:	8b 43 14             	mov    eax,DWORD PTR [ebx+0x14]
  50541f:	8b 53 10             	mov    edx,DWORD PTR [ebx+0x10]
  505422:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  505426:	8d 44 24 10          	lea    eax,[esp+0x10]
  50542a:	50                   	push   eax
  50542b:	51                   	push   ecx
  50542c:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  505430:	8b 53 18             	mov    edx,DWORD PTR [ebx+0x18]
  505433:	8b c8                	mov    ecx,eax
  505435:	51                   	push   ecx
  505436:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  50543a:	e8 01 85 1b 00       	call   0x6bd940
  50543f:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  505443:	d8 65 20             	fsub   DWORD PTR [ebp+0x20]
  505446:	83 c4 0c             	add    esp,0xc
  505449:	d8 6d 20             	fsubr  DWORD PTR [ebp+0x20]
  50544c:	d9 5b 1c             	fstp   DWORD PTR [ebx+0x1c]
  50544f:	e9 a3 00 00 00       	jmp    0x5054f7
  505454:	81 7b 1c 00 c0 79 44 	cmp    DWORD PTR [ebx+0x1c],0x4479c000
  50545b:	74 0a                	je     0x505467
  50545d:	83 7d 18 01          	cmp    DWORD PTR [ebp+0x18],0x1
  505461:	0f 85 90 00 00 00    	jne    0x5054f7
  505467:	8b 43 14             	mov    eax,DWORD PTR [ebx+0x14]
  50546a:	8b 53 10             	mov    edx,DWORD PTR [ebx+0x10]
  50546d:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  505471:	8d 44 24 10          	lea    eax,[esp+0x10]
  505475:	50                   	push   eax
  505476:	51                   	push   ecx
  505477:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  50547b:	8b 53 18             	mov    edx,DWORD PTR [ebx+0x18]
  50547e:	8b c8                	mov    ecx,eax
  505480:	51                   	push   ecx
  505481:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  505485:	e8 b6 84 1b 00       	call   0x6bd940
  50548a:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  50548e:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  505492:	d9 e0                	fchs
  505494:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  505498:	d9 5c 24 6c          	fstp   DWORD PTR [esp+0x6c]
  50549c:	89 44 24 74          	mov    DWORD PTR [esp+0x74],eax
  5054a0:	a1 90 5e 92 00       	mov    eax,ds:0x925e90
  5054a5:	83 c4 0c             	add    esp,0xc
  5054a8:	83 f8 06             	cmp    eax,0x6
  5054ab:	89 54 24 64          	mov    DWORD PTR [esp+0x64],edx
  5054af:	75 3f                	jne    0x5054f0
  5054b1:	6a 00                	push   0x0
  5054b3:	8d 4c 24 38          	lea    ecx,[esp+0x38]
  5054b7:	51                   	push   ecx
  5054b8:	8d 54 24 68          	lea    edx,[esp+0x68]
  5054bc:	52                   	push   edx
  5054bd:	8d 8c 24 a4 00 00 00 	lea    ecx,[esp+0xa4]
  5054c4:	c7 84 24 a4 00 00 00 	mov    DWORD PTR [esp+0xa4],0x0
  5054cb:	00 00 00 00 
  5054cf:	c7 84 24 a8 00 00 00 	mov    DWORD PTR [esp+0xa8],0x3
  5054d6:	03 00 00 00 
  5054da:	e8 91 43 28 00       	call   0x789870
  5054df:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  5054e3:	d8 64 24 34          	fsub   DWORD PTR [esp+0x34]
  5054e7:	d8 6c 24 34          	fsubr  DWORD PTR [esp+0x34]
  5054eb:	d9 5b 1c             	fstp   DWORD PTR [ebx+0x1c]
  5054ee:	eb 07                	jmp    0x5054f7
  5054f0:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  5054f4:	89 43 1c             	mov    DWORD PTR [ebx+0x1c],eax
  5054f7:	8b 4b 10             	mov    ecx,DWORD PTR [ebx+0x10]
  5054fa:	8b 53 14             	mov    edx,DWORD PTR [ebx+0x14]
  5054fd:	8b 43 18             	mov    eax,DWORD PTR [ebx+0x18]
  505500:	8d 7b 10             	lea    edi,[ebx+0x10]
  505503:	89 8c 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],ecx
  50550a:	8b 4d 10             	mov    ecx,DWORD PTR [ebp+0x10]
  50550d:	89 94 24 d4 00 00 00 	mov    DWORD PTR [esp+0xd4],edx
  505514:	51                   	push   ecx
  505515:	8d 94 24 24 02 00 00 	lea    edx,[esp+0x224]
  50551c:	52                   	push   edx
  50551d:	89 84 24 e0 00 00 00 	mov    DWORD PTR [esp+0xe0],eax
  505524:	e8 b7 fa f3 ff       	call   0x444fe0
  505529:	8b 45 1c             	mov    eax,DWORD PTR [ebp+0x1c]
  50552c:	83 c4 08             	add    esp,0x8
  50552f:	83 f8 02             	cmp    eax,0x2
  505532:	0f 85 b0 00 00 00    	jne    0x5055e8
  505538:	8b 43 1c             	mov    eax,DWORD PTR [ebx+0x1c]
  50553b:	3d 00 c0 79 44       	cmp    eax,0x4479c000
  505540:	0f 84 d9 02 00 00    	je     0x50581f
  505546:	3d 00 3c 1c 46       	cmp    eax,0x461c3c00
  50554b:	0f 84 ce 02 00 00    	je     0x50581f
  505551:	8d 84 24 d0 00 00 00 	lea    eax,[esp+0xd0]
  505558:	50                   	push   eax
  505559:	8d 8c 24 24 02 00 00 	lea    ecx,[esp+0x224]
  505560:	51                   	push   ecx
  505561:	8d 54 24 58          	lea    edx,[esp+0x58]
  505565:	52                   	push   edx
  505566:	e8 b5 97 f5 ff       	call   0x45ed20
  50556b:	8b 43 1c             	mov    eax,DWORD PTR [ebx+0x1c]
  50556e:	8d 4c 24 5c          	lea    ecx,[esp+0x5c]
  505572:	51                   	push   ecx
  505573:	8d 54 24 20          	lea    edx,[esp+0x20]
  505577:	89 44 24 68          	mov    DWORD PTR [esp+0x68],eax
  50557b:	52                   	push   edx
  50557c:	8d 44 24 74          	lea    eax,[esp+0x74]
  505580:	50                   	push   eax
  505581:	e8 1a a6 f5 ff       	call   0x45fba0
  505586:	8b 0d ec 23 8f 00    	mov    ecx,DWORD PTR ds:0x8f23ec
  50558c:	51                   	push   ecx
  50558d:	8d 54 24 6c          	lea    edx,[esp+0x6c]
  505591:	52                   	push   edx
  505592:	8d 44 24 30          	lea    eax,[esp+0x30]
  505596:	50                   	push   eax
  505597:	8d 8c 24 84 00 00 00 	lea    ecx,[esp+0x84]
  50559e:	51                   	push   ecx
  50559f:	e8 bc a6 f5 ff       	call   0x45fc60
  5055a4:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  5055a7:	83 c4 28             	add    esp,0x28
  5055aa:	6a 00                	push   0x0
  5055ac:	8d 54 24 14          	lea    edx,[esp+0x14]
  5055b0:	52                   	push   edx
  5055b1:	8d 44 24 68          	lea    eax,[esp+0x68]
  5055b5:	50                   	push   eax
  5055b6:	e8 f5 9c 1c 00       	call   0x6cf2b0
  5055bb:	85 c0                	test   eax,eax
  5055bd:	0f 84 5c 02 00 00    	je     0x50581f
  5055c3:	d9 43 28             	fld    DWORD PTR [ebx+0x28]
  5055c6:	8b 4b 20             	mov    ecx,DWORD PTR [ebx+0x20]
  5055c9:	8b 53 24             	mov    edx,DWORD PTR [ebx+0x24]
  5055cc:	d9 e0                	fchs
  5055ce:	d9 9c 24 b8 00 00 00 	fstp   DWORD PTR [esp+0xb8]
  5055d5:	89 8c 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],ecx
  5055dc:	89 94 24 b4 00 00 00 	mov    DWORD PTR [esp+0xb4],edx
  5055e3:	e9 9f 01 00 00       	jmp    0x505787
  5055e8:	83 f8 01             	cmp    eax,0x1
  5055eb:	0f 85 95 00 00 00    	jne    0x505686
  5055f1:	8d 84 24 d0 00 00 00 	lea    eax,[esp+0xd0]
  5055f8:	50                   	push   eax
  5055f9:	8d 8c 24 24 02 00 00 	lea    ecx,[esp+0x224]
  505600:	51                   	push   ecx
  505601:	8d 54 24 58          	lea    edx,[esp+0x58]
  505605:	52                   	push   edx
  505606:	e8 15 97 f5 ff       	call   0x45ed20
  50560b:	a1 1c 29 8f 00       	mov    eax,ds:0x8f291c
  505610:	8d 4c 24 5c          	lea    ecx,[esp+0x5c]
  505614:	51                   	push   ecx
  505615:	8d 54 24 20          	lea    edx,[esp+0x20]
  505619:	89 44 24 3c          	mov    DWORD PTR [esp+0x3c],eax
  50561d:	52                   	push   edx
  50561e:	8d 44 24 74          	lea    eax,[esp+0x74]
  505622:	50                   	push   eax
  505623:	e8 78 a5 f5 ff       	call   0x45fba0
  505628:	8b 4c 24 44          	mov    ecx,DWORD PTR [esp+0x44]
  50562c:	51                   	push   ecx
  50562d:	8d 54 24 6c          	lea    edx,[esp+0x6c]
  505631:	52                   	push   edx
  505632:	8d 44 24 30          	lea    eax,[esp+0x30]
  505636:	50                   	push   eax
  505637:	8d 8c 24 84 00 00 00 	lea    ecx,[esp+0x84]
  50563e:	51                   	push   ecx
  50563f:	e8 1c a6 f5 ff       	call   0x45fc60
  505644:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  505647:	83 c4 28             	add    esp,0x28
  50564a:	6a 00                	push   0x0
  50564c:	8d 54 24 14          	lea    edx,[esp+0x14]
  505650:	52                   	push   edx
  505651:	8d 44 24 68          	lea    eax,[esp+0x68]
  505655:	50                   	push   eax
  505656:	e8 55 9c 1c 00       	call   0x6cf2b0
  50565b:	85 c0                	test   eax,eax
  50565d:	0f 84 bc 01 00 00    	je     0x50581f
  505663:	8b 4b 20             	mov    ecx,DWORD PTR [ebx+0x20]
  505666:	8b 53 24             	mov    edx,DWORD PTR [ebx+0x24]
  505669:	8b 43 28             	mov    eax,DWORD PTR [ebx+0x28]
  50566c:	89 8c 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],ecx
  505673:	89 94 24 b4 00 00 00 	mov    DWORD PTR [esp+0xb4],edx
  50567a:	89 84 24 b8 00 00 00 	mov    DWORD PTR [esp+0xb8],eax
  505681:	e9 01 01 00 00       	jmp    0x505787
  505686:	83 f8 03             	cmp    eax,0x3
  505689:	74 09                	je     0x505694
  50568b:	83 f8 04             	cmp    eax,0x4
  50568e:	0f 85 a1 00 00 00    	jne    0x505735
  505694:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  505698:	83 f8 11             	cmp    eax,0x11
  50569b:	0f 84 94 00 00 00    	je     0x505735
  5056a1:	83 f8 12             	cmp    eax,0x12
  5056a4:	0f 84 8b 00 00 00    	je     0x505735
  5056aa:	83 f8 14             	cmp    eax,0x14
  5056ad:	0f 84 82 00 00 00    	je     0x505735
  5056b3:	83 f8 13             	cmp    eax,0x13
  5056b6:	74 7d                	je     0x505735
  5056b8:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  5056bb:	e8 80 b6 f0 ff       	call   0x410d40
  5056c0:	85 c0                	test   eax,eax
  5056c2:	74 71                	je     0x505735
  5056c4:	8b 10                	mov    edx,DWORD PTR [eax]
  5056c6:	8b c8                	mov    ecx,eax
  5056c8:	ff 52 10             	call   DWORD PTR [edx+0x10]
  5056cb:	8b d8                	mov    ebx,eax
  5056cd:	85 db                	test   ebx,ebx
  5056cf:	74 61                	je     0x505732
  5056d1:	8d 43 20             	lea    eax,[ebx+0x20]
  5056d4:	50                   	push   eax
  5056d5:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  5056d9:	51                   	push   ecx
  5056da:	8b cf                	mov    ecx,edi
  5056dc:	e8 0f ac f0 ff       	call   0x4102f0
  5056e1:	8d 54 24 10          	lea    edx,[esp+0x10]
  5056e5:	52                   	push   edx
  5056e6:	8b c2                	mov    eax,edx
  5056e8:	50                   	push   eax
  5056e9:	e8 a2 9d f5 ff       	call   0x45f490
  5056ee:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  5056f2:	d8 4b 54             	fmul   DWORD PTR [ebx+0x54]
  5056f5:	83 c4 08             	add    esp,0x8
  5056f8:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  5056fc:	d8 4b 58             	fmul   DWORD PTR [ebx+0x58]
  5056ff:	de c1                	faddp  st(1),st
  505701:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  505705:	d8 4b 50             	fmul   DWORD PTR [ebx+0x50]
  505708:	de c1                	faddp  st(1),st
  50570a:	d8 15 24 29 8f 00    	fcom   DWORD PTR ds:0x8f2924
  505710:	df e0                	fnstsw ax
  505712:	f6 c4 01             	test   ah,0x1
  505715:	0f 85 02 01 00 00    	jne    0x50581d
  50571b:	d8 25 24 29 8f 00    	fsub   DWORD PTR ds:0x8f2924
  505721:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  505727:	d8 25 24 29 8f 00    	fsub   DWORD PTR ds:0x8f2924
  50572d:	de f9                	fdivp  st(1),st
  50572f:	d9 5d 14             	fstp   DWORD PTR [ebp+0x14]
  505732:	8b 5d 0c             	mov    ebx,DWORD PTR [ebp+0xc]
  505735:	8d 8c 24 d0 00 00 00 	lea    ecx,[esp+0xd0]
  50573c:	51                   	push   ecx
  50573d:	8d 94 24 24 02 00 00 	lea    edx,[esp+0x224]
  505744:	52                   	push   edx
  505745:	8d 44 24 58          	lea    eax,[esp+0x58]
  505749:	50                   	push   eax
  50574a:	e8 d1 95 f5 ff       	call   0x45ed20
  50574f:	83 c4 0c             	add    esp,0xc
  505752:	6a 00                	push   0x0
  505754:	8d 4c 24 54          	lea    ecx,[esp+0x54]
  505758:	51                   	push   ecx
  505759:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  50575c:	e8 8f 91 1b 00       	call   0x6be8f0
  505761:	85 c0                	test   eax,eax
  505763:	0f 84 b6 00 00 00    	je     0x50581f
  505769:	8b 53 20             	mov    edx,DWORD PTR [ebx+0x20]
  50576c:	8b 43 24             	mov    eax,DWORD PTR [ebx+0x24]
  50576f:	8b 4b 28             	mov    ecx,DWORD PTR [ebx+0x28]
  505772:	89 94 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],edx
  505779:	89 84 24 b4 00 00 00 	mov    DWORD PTR [esp+0xb4],eax
  505780:	89 8c 24 b8 00 00 00 	mov    DWORD PTR [esp+0xb8],ecx
  505787:	8b 56 40             	mov    edx,DWORD PTR [esi+0x40]
  50578a:	8b 46 44             	mov    eax,DWORD PTR [esi+0x44]
  50578d:	8b 4e 48             	mov    ecx,DWORD PTR [esi+0x48]
  505790:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  505794:	8d 54 24 50          	lea    edx,[esp+0x50]
  505798:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  50579c:	52                   	push   edx
  50579d:	8d 44 24 44          	lea    eax,[esp+0x44]
  5057a1:	89 4c 24 1c          	mov    DWORD PTR [esp+0x1c],ecx
  5057a5:	50                   	push   eax
  5057a6:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  5057aa:	e8 41 ab f0 ff       	call   0x4102f0
  5057af:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  5057b3:	d8 4c 24 48          	fmul   DWORD PTR [esp+0x48]
  5057b7:	8b 45 1c             	mov    eax,DWORD PTR [ebp+0x1c]
  5057ba:	48                   	dec    eax
  5057bb:	d9 44 24 44          	fld    DWORD PTR [esp+0x44]
  5057bf:	d8 4c 24 44          	fmul   DWORD PTR [esp+0x44]
  5057c3:	c7 44 24 78 00 00 80 	mov    DWORD PTR [esp+0x78],0x3f800000
  5057ca:	3f 
  5057cb:	de c1                	faddp  st(1),st
  5057cd:	d9 44 24 40          	fld    DWORD PTR [esp+0x40]
  5057d1:	d8 4c 24 40          	fmul   DWORD PTR [esp+0x40]
  5057d5:	de c1                	faddp  st(1),st
  5057d7:	d9 5c 24 28          	fstp   DWORD PTR [esp+0x28]
  5057db:	d9 05 60 9c 89 00    	fld    DWORD PTR ds:0x899c60
  5057e1:	d9 05 64 9c 89 00    	fld    DWORD PTR ds:0x899c64
  5057e7:	74 15                	je     0x5057fe
  5057e9:	48                   	dec    eax
  5057ea:	75 22                	jne    0x50580e
  5057ec:	dd d8                	fstp   st(0)
  5057ee:	dd d8                	fstp   st(0)
  5057f0:	d9 05 60 9c 89 00    	fld    DWORD PTR ds:0x899c60
  5057f6:	d9 05 64 9c 89 00    	fld    DWORD PTR ds:0x899c64
  5057fc:	eb 10                	jmp    0x50580e
  5057fe:	dd d8                	fstp   st(0)
  505800:	dd d8                	fstp   st(0)
  505802:	d9 05 70 9c 89 00    	fld    DWORD PTR ds:0x899c70
  505808:	d9 05 74 9c 89 00    	fld    DWORD PTR ds:0x899c74
  50580e:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  505812:	d8 d9                	fcomp  st(1)
  505814:	df e0                	fnstsw ax
  505816:	f6 c4 41             	test   ah,0x41
  505819:	75 0d                	jne    0x505828
  50581b:	dd d8                	fstp   st(0)
  50581d:	dd d8                	fstp   st(0)
  50581f:	33 c0                	xor    eax,eax
  505821:	5f                   	pop    edi
  505822:	5e                   	pop    esi
  505823:	5b                   	pop    ebx
  505824:	8b e5                	mov    esp,ebp
  505826:	5d                   	pop    ebp
  505827:	c3                   	ret
  505828:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  50582c:	d8 da                	fcomp  st(2)
  50582e:	df e0                	fnstsw ax
  505830:	f6 c4 41             	test   ah,0x41
  505833:	75 18                	jne    0x50584d
  505835:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  505839:	d8 e2                	fsub   st,st(2)
  50583b:	d9 c9                	fxch   st(1)
  50583d:	d8 e2                	fsub   st,st(2)
  50583f:	de f9                	fdivp  st(1),st
  505841:	d8 2d 6c 09 89 00    	fsubr  DWORD PTR ds:0x89096c
  505847:	d9 5c 24 78          	fstp   DWORD PTR [esp+0x78]
  50584b:	eb 02                	jmp    0x50584f
  50584d:	dd d8                	fstp   st(0)
  50584f:	8d 4c 24 40          	lea    ecx,[esp+0x40]
  505853:	dd d8                	fstp   st(0)
  505855:	51                   	push   ecx
  505856:	8b d1                	mov    edx,ecx
  505858:	52                   	push   edx
  505859:	e8 32 9c f5 ff       	call   0x45f490
  50585e:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  505861:	83 c4 08             	add    esp,0x8
  505864:	50                   	push   eax
  505865:	8d 8c 24 b4 02 00 00 	lea    ecx,[esp+0x2b4]
  50586c:	e8 ff f7 f3 ff       	call   0x445070
  505871:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  505875:	51                   	push   ecx
  505876:	8d 8c 24 e4 02 00 00 	lea    ecx,[esp+0x2e4]
  50587d:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  505884:	00 
  505885:	c7 44 24 18 00 00 00 	mov    DWORD PTR [esp+0x18],0x0
  50588c:	00 
  50588d:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  505894:	00 
  505895:	c7 44 24 20 00 00 00 	mov    DWORD PTR [esp+0x20],0x0
  50589c:	00 
  50589d:	e8 fe f6 f3 ff       	call   0x444fa0
  5058a2:	8d 94 24 b0 00 00 00 	lea    edx,[esp+0xb0]
  5058a9:	52                   	push   edx
  5058aa:	8d 84 24 b4 02 00 00 	lea    eax,[esp+0x2b4]
  5058b1:	50                   	push   eax
  5058b2:	8d 8c 24 08 01 00 00 	lea    ecx,[esp+0x108]
  5058b9:	51                   	push   ecx
  5058ba:	e8 61 94 f5 ff       	call   0x45ed20
  5058bf:	d9 84 24 14 01 00 00 	fld    DWORD PTR [esp+0x114]
  5058c6:	d8 4c 24 54          	fmul   DWORD PTR [esp+0x54]
  5058ca:	8a 84 24 88 00 00 00 	mov    al,BYTE PTR [esp+0x88]
  5058d1:	d9 84 24 10 01 00 00 	fld    DWORD PTR [esp+0x110]
  5058d8:	83 c4 0c             	add    esp,0xc
  5058db:	a8 01                	test   al,0x1
  5058dd:	d8 4c 24 44          	fmul   DWORD PTR [esp+0x44]
  5058e1:	de c1                	faddp  st(1),st
  5058e3:	d9 44 24 40          	fld    DWORD PTR [esp+0x40]
  5058e7:	d8 8c 24 00 01 00 00 	fmul   DWORD PTR [esp+0x100]
  5058ee:	de c1                	faddp  st(1),st
  5058f0:	d9 5c 24 38          	fstp   DWORD PTR [esp+0x38]
  5058f4:	74 0c                	je     0x505902
  5058f6:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  5058fa:	d9 e1                	fabs
  5058fc:	d9 5c 24 38          	fstp   DWORD PTR [esp+0x38]
  505900:	eb 19                	jmp    0x50591b
  505902:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  505906:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  50590c:	df e0                	fnstsw ax
  50590e:	f6 c4 05             	test   ah,0x5
  505911:	7a 08                	jp     0x50591b
  505913:	c7 44 24 38 00 00 00 	mov    DWORD PTR [esp+0x38],0x0
  50591a:	00 
  50591b:	8b 16                	mov    edx,DWORD PTR [esi]
  50591d:	89 94 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],edx
  505924:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  505927:	89 84 24 a4 00 00 00 	mov    DWORD PTR [esp+0xa4],eax
  50592e:	8b 4e 20             	mov    ecx,DWORD PTR [esi+0x20]
  505931:	89 8c 24 a8 00 00 00 	mov    DWORD PTR [esp+0xa8],ecx
  505938:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  50593b:	89 94 24 80 00 00 00 	mov    DWORD PTR [esp+0x80],edx
  505942:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  505945:	89 84 24 84 00 00 00 	mov    DWORD PTR [esp+0x84],eax
  50594c:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  50594f:	89 8c 24 88 00 00 00 	mov    DWORD PTR [esp+0x88],ecx
  505956:	8b 56 08             	mov    edx,DWORD PTR [esi+0x8]
  505959:	89 94 24 e0 00 00 00 	mov    DWORD PTR [esp+0xe0],edx
  505960:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  505963:	89 84 24 e4 00 00 00 	mov    DWORD PTR [esp+0xe4],eax
  50596a:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  50596d:	89 8c 24 e8 00 00 00 	mov    DWORD PTR [esp+0xe8],ecx
  505974:	56                   	push   esi
  505975:	8d 8c 24 34 03 00 00 	lea    ecx,[esp+0x334]
  50597c:	e8 ef f6 f3 ff       	call   0x445070
  505981:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  505984:	8b 42 0c             	mov    eax,DWORD PTR [edx+0xc]
  505987:	8d 4c 24 50          	lea    ecx,[esp+0x50]
  50598b:	51                   	push   ecx
  50598c:	8d 94 24 34 03 00 00 	lea    edx,[esp+0x334]
  505993:	89 44 24 30          	mov    DWORD PTR [esp+0x30],eax
  505997:	52                   	push   edx
  505998:	8d 84 24 28 01 00 00 	lea    eax,[esp+0x128]
  50599f:	50                   	push   eax
  5059a0:	e8 7b 93 f5 ff       	call   0x45ed20
  5059a5:	d9 84 24 34 01 00 00 	fld    DWORD PTR [esp+0x134]
  5059ac:	d8 74 24 38          	fdiv   DWORD PTR [esp+0x38]
  5059b0:	8b 4c 24 5c          	mov    ecx,DWORD PTR [esp+0x5c]
  5059b4:	8b 54 24 60          	mov    edx,DWORD PTR [esp+0x60]
  5059b8:	8b 44 24 64          	mov    eax,DWORD PTR [esp+0x64]
  5059bc:	89 8c 24 fc 00 00 00 	mov    DWORD PTR [esp+0xfc],ecx
  5059c3:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  5059c7:	89 94 24 00 01 00 00 	mov    DWORD PTR [esp+0x100],edx
  5059ce:	8b 54 24 50          	mov    edx,DWORD PTR [esp+0x50]
  5059d2:	89 8c 24 1c 01 00 00 	mov    DWORD PTR [esp+0x11c],ecx
  5059d9:	8b 4c 24 3c          	mov    ecx,DWORD PTR [esp+0x3c]
  5059dd:	89 84 24 04 01 00 00 	mov    DWORD PTR [esp+0x104],eax
  5059e4:	8b 44 24 54          	mov    eax,DWORD PTR [esp+0x54]
  5059e8:	89 94 24 20 01 00 00 	mov    DWORD PTR [esp+0x120],edx
  5059ef:	8d 14 cd 68 28 8f 00 	lea    edx,[ecx*8+0x8f2868]
  5059f6:	83 c4 0c             	add    esp,0xc
  5059f9:	89 84 24 18 01 00 00 	mov    DWORD PTR [esp+0x118],eax
  505a00:	89 54 24 34          	mov    DWORD PTR [esp+0x34],edx
  505a04:	c7 44 24 2c 02 00 00 	mov    DWORD PTR [esp+0x2c],0x2
  505a0b:	00 
  505a0c:	d9 5c 24 3c          	fstp   DWORD PTR [esp+0x3c]
  505a10:	8b 44 24 34          	mov    eax,DWORD PTR [esp+0x34]
  505a14:	8b 30                	mov    esi,DWORD PTR [eax]
  505a16:	85 f6                	test   esi,esi
  505a18:	0f 84 30 04 00 00    	je     0x505e4e
  505a1e:	83 7d 1c 02          	cmp    DWORD PTR [ebp+0x1c],0x2
  505a22:	75 15                	jne    0x505a39
  505a24:	6a 00                	push   0x0
  505a26:	6a 00                	push   0x0
  505a28:	68 62 fe 94 33       	push   0x3394fe62
  505a2d:	e8 ce d9 ff ff       	call   0x503400
  505a32:	83 c4 0c             	add    esp,0xc
  505a35:	8b f8                	mov    edi,eax
  505a37:	eb 0a                	jmp    0x505a43
  505a39:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  505a3c:	8b 3c 8d 14 51 91 00 	mov    edi,DWORD PTR [ecx*4+0x915114]
  505a43:	85 ff                	test   edi,edi
  505a45:	0f 84 03 04 00 00    	je     0x505e4e
  505a4b:	f6 44 24 7c 04       	test   BYTE PTR [esp+0x7c],0x4
  505a50:	8b 55 14             	mov    edx,DWORD PTR [ebp+0x14]
  505a53:	89 15 9c 59 91 00    	mov    DWORD PTR ds:0x91599c,edx
  505a59:	74 2c                	je     0x505a87
  505a5b:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  505a5f:	d9 46 18             	fld    DWORD PTR [esi+0x18]
  505a62:	e8 89 eb 2b 00       	call   0x7c45f0
  505a67:	d8 4d 14             	fmul   DWORD PTR [ebp+0x14]
  505a6a:	d9 15 9c 59 91 00    	fst    DWORD PTR ds:0x91599c
  505a70:	d8 1d 6c 09 89 00    	fcomp  DWORD PTR ds:0x89096c
  505a76:	df e0                	fnstsw ax
  505a78:	f6 c4 41             	test   ah,0x41
  505a7b:	75 0a                	jne    0x505a87
  505a7d:	c7 05 9c 59 91 00 00 	mov    DWORD PTR ds:0x91599c,0x3f800000
  505a84:	00 80 3f 
  505a87:	d9 46 04             	fld    DWORD PTR [esi+0x4]
  505a8a:	d8 26                	fsub   DWORD PTR [esi]
  505a8c:	d8 0d 9c 59 91 00    	fmul   DWORD PTR ds:0x91599c
  505a92:	d8 06                	fadd   DWORD PTR [esi]
  505a94:	d9 54 24 30          	fst    DWORD PTR [esp+0x30]
  505a98:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  505a9e:	df e0                	fnstsw ax
  505aa0:	f6 c4 41             	test   ah,0x41
  505aa3:	0f 8b a5 03 00 00    	jnp    0x505e4e
  505aa9:	8b 46 1c             	mov    eax,DWORD PTR [esi+0x1c]
  505aac:	50                   	push   eax
  505aad:	8d 8c 24 14 01 00 00 	lea    ecx,[esp+0x114]
  505ab4:	51                   	push   ecx
  505ab5:	8d 94 24 f8 00 00 00 	lea    edx,[esp+0xf8]
  505abc:	52                   	push   edx
  505abd:	8d 44 24 1c          	lea    eax,[esp+0x1c]
  505ac1:	50                   	push   eax
  505ac2:	e8 79 9b f5 ff       	call   0x45f640
  505ac7:	d9 44 24 4c          	fld    DWORD PTR [esp+0x4c]
  505acb:	d8 5e 20             	fcomp  DWORD PTR [esi+0x20]
  505ace:	83 c4 10             	add    esp,0x10
  505ad1:	df e0                	fnstsw ax
  505ad3:	f6 c4 05             	test   ah,0x5
  505ad6:	7a 07                	jp     0x505adf
  505ad8:	8b 4e 20             	mov    ecx,DWORD PTR [esi+0x20]
  505adb:	89 4c 24 3c          	mov    DWORD PTR [esp+0x3c],ecx
  505adf:	d9 44 24 3c          	fld    DWORD PTR [esp+0x3c]
  505ae3:	d8 5e 24             	fcomp  DWORD PTR [esi+0x24]
  505ae6:	df e0                	fnstsw ax
  505ae8:	f6 c4 41             	test   ah,0x41
  505aeb:	75 07                	jne    0x505af4
  505aed:	8b 56 24             	mov    edx,DWORD PTR [esi+0x24]
  505af0:	89 54 24 3c          	mov    DWORD PTR [esp+0x3c],edx
  505af4:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  505af8:	8d 8c 24 30 01 00 00 	lea    ecx,[esp+0x130]
  505aff:	d8 4c 24 3c          	fmul   DWORD PTR [esp+0x3c]
  505b03:	d8 4d 28             	fmul   DWORD PTR [ebp+0x28]
  505b06:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  505b0a:	e8 21 af 1b 00       	call   0x6c0a30
  505b0f:	d9 05 9c 59 91 00    	fld    DWORD PTR ds:0x91599c
  505b15:	d8 4e 08             	fmul   DWORD PTR [esi+0x8]
  505b18:	d9 9c 24 98 00 00 00 	fstp   DWORD PTR [esp+0x98]
  505b1f:	d9 05 9c 59 91 00    	fld    DWORD PTR ds:0x91599c
  505b25:	d8 4e 0c             	fmul   DWORD PTR [esi+0xc]
  505b28:	d9 9c 24 cc 00 00 00 	fstp   DWORD PTR [esp+0xcc]
  505b2f:	d9 05 9c 59 91 00    	fld    DWORD PTR ds:0x91599c
  505b35:	d8 4e 10             	fmul   DWORD PTR [esi+0x10]
  505b38:	d9 9c 24 c4 00 00 00 	fstp   DWORD PTR [esp+0xc4]
  505b3f:	d9 05 9c 59 91 00    	fld    DWORD PTR ds:0x91599c
  505b45:	d8 4e 14             	fmul   DWORD PTR [esi+0x14]
  505b48:	d8 4c 24 78          	fmul   DWORD PTR [esp+0x78]
  505b4c:	dc c0                	fadd   st(0),st
  505b4e:	d9 54 24 28          	fst    DWORD PTR [esp+0x28]
  505b52:	d8 1d d8 9d 89 00    	fcomp  DWORD PTR ds:0x899dd8
  505b58:	df e0                	fnstsw ax
  505b5a:	f6 c4 41             	test   ah,0x41
  505b5d:	75 08                	jne    0x505b67
  505b5f:	c7 44 24 28 00 00 7f 	mov    DWORD PTR [esp+0x28],0x437f0000
  505b66:	43 
  505b67:	8b 45 1c             	mov    eax,DWORD PTR [ebp+0x1c]
  505b6a:	85 c0                	test   eax,eax
  505b6c:	0f 85 a4 00 00 00    	jne    0x505c16
  505b72:	8d 84 24 e0 00 00 00 	lea    eax,[esp+0xe0]
  505b79:	50                   	push   eax
  505b7a:	8b c8                	mov    ecx,eax
  505b7c:	51                   	push   ecx
  505b7d:	e8 0e 99 f5 ff       	call   0x45f490
  505b82:	8b 75 08             	mov    esi,DWORD PTR [ebp+0x8]
  505b85:	83 c4 08             	add    esp,0x8
  505b88:	8d 94 24 f0 00 00 00 	lea    edx,[esp+0xf0]
  505b8f:	52                   	push   edx
  505b90:	8d 44 24 64          	lea    eax,[esp+0x64]
  505b94:	50                   	push   eax
  505b95:	8b ce                	mov    ecx,esi
  505b97:	e8 a4 8d 1b 00       	call   0x6be940
  505b9c:	8b ce                	mov    ecx,esi
  505b9e:	e8 0d 8b 1b 00       	call   0x6be6b0
  505ba3:	89 84 24 c8 00 00 00 	mov    DWORD PTR [esp+0xc8],eax
  505baa:	db 84 24 c8 00 00 00 	fild   DWORD PTR [esp+0xc8]
  505bb1:	d8 7c 24 60          	fdivr  DWORD PTR [esp+0x60]
  505bb5:	d8 0d 20 29 8f 00    	fmul   DWORD PTR ds:0x8f2920
  505bbb:	d9 1d 38 60 91 00    	fstp   DWORD PTR ds:0x916038
  505bc1:	8b 0d 38 60 91 00    	mov    ecx,DWORD PTR ds:0x916038
  505bc7:	51                   	push   ecx
  505bc8:	e8 e3 f2 f3 ff       	call   0x444eb0
  505bcd:	8d 94 24 e4 00 00 00 	lea    edx,[esp+0xe4]
  505bd4:	50                   	push   eax
  505bd5:	52                   	push   edx
  505bd6:	8d 84 24 fc 02 00 00 	lea    eax,[esp+0x2fc]
  505bdd:	50                   	push   eax
  505bde:	e8 9d 7d 1b 00       	call   0x6bd980
  505be3:	8d 8c 24 b0 00 00 00 	lea    ecx,[esp+0xb0]
  505bea:	51                   	push   ecx
  505beb:	8d 94 24 04 03 00 00 	lea    edx,[esp+0x304]
  505bf2:	52                   	push   edx
  505bf3:	8b c1                	mov    eax,ecx
  505bf5:	50                   	push   eax
  505bf6:	e8 45 7d 1b 00       	call   0x6bd940
  505bfb:	8d 8c 24 9c 00 00 00 	lea    ecx,[esp+0x9c]
  505c02:	51                   	push   ecx
  505c03:	8d 94 24 10 03 00 00 	lea    edx,[esp+0x310]
  505c0a:	52                   	push   edx
  505c0b:	8b c1                	mov    eax,ecx
  505c0d:	50                   	push   eax
  505c0e:	e8 2d 7d 1b 00       	call   0x6bd940
  505c13:	83 c4 28             	add    esp,0x28
  505c16:	8b 74 24 30          	mov    esi,DWORD PTR [esp+0x30]
  505c1a:	56                   	push   esi
  505c1b:	8d 8c 24 a4 00 00 00 	lea    ecx,[esp+0xa4]
  505c22:	e8 b9 c6 ef ff       	call   0x4022e0
  505c27:	56                   	push   esi
  505c28:	8d 8c 24 84 00 00 00 	lea    ecx,[esp+0x84]
  505c2f:	e8 ac c6 ef ff       	call   0x4022e0
  505c34:	83 7d 1c 02          	cmp    DWORD PTR [ebp+0x1c],0x2
  505c38:	75 38                	jne    0x505c72
  505c3a:	d9 43 18             	fld    DWORD PTR [ebx+0x18]
  505c3d:	d8 63 1c             	fsub   DWORD PTR [ebx+0x1c]
  505c40:	d8 1d 8c 9c 89 00    	fcomp  DWORD PTR ds:0x899c8c
  505c46:	df e0                	fnstsw ax
  505c48:	f6 c4 05             	test   ah,0x5
  505c4b:	7a 12                	jp     0x505c5f
  505c4d:	d9 05 ec 23 8f 00    	fld    DWORD PTR ds:0x8f23ec
  505c53:	51                   	push   ecx
  505c54:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  505c5a:	d9 1c 24             	fstp   DWORD PTR [esp]
  505c5d:	eb 07                	jmp    0x505c66
  505c5f:	8b 0d ec 23 8f 00    	mov    ecx,DWORD PTR ds:0x8f23ec
  505c65:	51                   	push   ecx
  505c66:	8d 8c 24 84 00 00 00 	lea    ecx,[esp+0x84]
  505c6d:	e8 6e c6 ef ff       	call   0x4022e0
  505c72:	8b 45 24             	mov    eax,DWORD PTR [ebp+0x24]
  505c75:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  505c79:	85 c0                	test   eax,eax
  505c7b:	74 0f                	je     0x505c8c
  505c7d:	e8 fe ee 2b 00       	call   0x7c4b80
  505c82:	8b f0                	mov    esi,eax
  505c84:	8b 45 24             	mov    eax,DWORD PTR [ebp+0x24]
  505c87:	c1 e6 18             	shl    esi,0x18
  505c8a:	eb 38                	jmp    0x505cc4
  505c8c:	e8 ef ee 2b 00       	call   0x7c4b80
  505c91:	d9 84 24 c4 00 00 00 	fld    DWORD PTR [esp+0xc4]
  505c98:	8b f0                	mov    esi,eax
  505c9a:	c1 e6 08             	shl    esi,0x8
  505c9d:	e8 de ee 2b 00       	call   0x7c4b80
  505ca2:	d9 84 24 cc 00 00 00 	fld    DWORD PTR [esp+0xcc]
  505ca9:	0b f0                	or     esi,eax
  505cab:	c1 e6 08             	shl    esi,0x8
  505cae:	e8 cd ee 2b 00       	call   0x7c4b80
  505cb3:	d9 84 24 98 00 00 00 	fld    DWORD PTR [esp+0x98]
  505cba:	0b f0                	or     esi,eax
  505cbc:	c1 e6 08             	shl    esi,0x8
  505cbf:	e8 bc ee 2b 00       	call   0x7c4b80
  505cc4:	0b f0                	or     esi,eax
  505cc6:	8d 94 24 80 00 00 00 	lea    edx,[esp+0x80]
  505ccd:	52                   	push   edx
  505cce:	8d 84 24 14 02 00 00 	lea    eax,[esp+0x214]
  505cd5:	50                   	push   eax
  505cd6:	8d 8c 24 98 02 00 00 	lea    ecx,[esp+0x298]
  505cdd:	51                   	push   ecx
  505cde:	8d 8c 24 ac 00 00 00 	lea    ecx,[esp+0xac]
  505ce5:	89 b4 24 bc 01 00 00 	mov    DWORD PTR [esp+0x1bc],esi
  505cec:	89 b4 24 c0 01 00 00 	mov    DWORD PTR [esp+0x1c0],esi
  505cf3:	89 b4 24 c4 01 00 00 	mov    DWORD PTR [esp+0x1c4],esi
  505cfa:	89 b4 24 c8 01 00 00 	mov    DWORD PTR [esp+0x1c8],esi
  505d01:	e8 4a a3 f6 ff       	call   0x470050
  505d06:	8b c8                	mov    ecx,eax
  505d08:	e8 e3 a5 f0 ff       	call   0x4102f0
  505d0d:	50                   	push   eax
  505d0e:	8d 94 24 f4 01 00 00 	lea    edx,[esp+0x1f4]
  505d15:	52                   	push   edx
  505d16:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  505d1a:	e8 01 a3 f6 ff       	call   0x470020
  505d1f:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  505d22:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  505d25:	8b 00                	mov    eax,DWORD PTR [eax]
  505d27:	8d 8c 24 80 00 00 00 	lea    ecx,[esp+0x80]
  505d2e:	d9 c9                	fxch   st(1)
  505d30:	51                   	push   ecx
  505d31:	d9 9c 24 38 01 00 00 	fstp   DWORD PTR [esp+0x138]
  505d38:	8d 94 24 a4 02 00 00 	lea    edx,[esp+0x2a4]
  505d3f:	52                   	push   edx
  505d40:	d9 9c 24 40 01 00 00 	fstp   DWORD PTR [esp+0x140]
  505d47:	8d 8c 24 a8 00 00 00 	lea    ecx,[esp+0xa8]
  505d4e:	89 84 24 38 01 00 00 	mov    DWORD PTR [esp+0x138],eax
  505d55:	e8 96 a5 f0 ff       	call   0x4102f0
  505d5a:	50                   	push   eax
  505d5b:	8d 84 24 d4 01 00 00 	lea    eax,[esp+0x1d4]
  505d62:	50                   	push   eax
  505d63:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  505d67:	e8 b4 a2 f6 ff       	call   0x470020
  505d6c:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  505d6f:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  505d72:	8b 08                	mov    ecx,DWORD PTR [eax]
  505d74:	8d 94 24 80 00 00 00 	lea    edx,[esp+0x80]
  505d7b:	d9 c9                	fxch   st(1)
  505d7d:	52                   	push   edx
  505d7e:	d9 9c 24 48 01 00 00 	fstp   DWORD PTR [esp+0x148]
  505d85:	8d 84 24 74 02 00 00 	lea    eax,[esp+0x274]
  505d8c:	89 8c 24 44 01 00 00 	mov    DWORD PTR [esp+0x144],ecx
  505d93:	d9 9c 24 4c 01 00 00 	fstp   DWORD PTR [esp+0x14c]
  505d9a:	50                   	push   eax
  505d9b:	8d 8c 24 a8 00 00 00 	lea    ecx,[esp+0xa8]
  505da2:	e8 79 a2 f6 ff       	call   0x470020
  505da7:	50                   	push   eax
  505da8:	8d 8c 24 64 02 00 00 	lea    ecx,[esp+0x264]
  505daf:	51                   	push   ecx
  505db0:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  505db4:	e8 67 a2 f6 ff       	call   0x470020
  505db9:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  505dbc:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  505dbf:	8b 10                	mov    edx,DWORD PTR [eax]
  505dc1:	8d 84 24 80 00 00 00 	lea    eax,[esp+0x80]
  505dc8:	d9 c9                	fxch   st(1)
  505dca:	50                   	push   eax
  505dcb:	d9 9c 24 58 01 00 00 	fstp   DWORD PTR [esp+0x158]
  505dd2:	8d 8c 24 84 02 00 00 	lea    ecx,[esp+0x284]
  505dd9:	89 94 24 54 01 00 00 	mov    DWORD PTR [esp+0x154],edx
  505de0:	d9 9c 24 5c 01 00 00 	fstp   DWORD PTR [esp+0x15c]
  505de7:	51                   	push   ecx
  505de8:	8d 94 24 e8 01 00 00 	lea    edx,[esp+0x1e8]
  505def:	52                   	push   edx
  505df0:	8d 8c 24 ac 00 00 00 	lea    ecx,[esp+0xac]
  505df7:	e8 54 a2 f6 ff       	call   0x470050
  505dfc:	8b c8                	mov    ecx,eax
  505dfe:	e8 1d a2 f6 ff       	call   0x470020
  505e03:	50                   	push   eax
  505e04:	8d 84 24 04 02 00 00 	lea    eax,[esp+0x204]
  505e0b:	50                   	push   eax
  505e0c:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  505e10:	e8 0b a2 f6 ff       	call   0x470020
  505e15:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  505e18:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  505e1b:	8b 08                	mov    ecx,DWORD PTR [eax]
  505e1d:	6a 00                	push   0x0
  505e1f:	d9 c9                	fxch   st(1)
  505e21:	6a 00                	push   0x0
  505e23:	d9 9c 24 6c 01 00 00 	fstp   DWORD PTR [esp+0x16c]
  505e2a:	68 b0 7a 98 00       	push   0x987ab0
  505e2f:	57                   	push   edi
  505e30:	d9 9c 24 78 01 00 00 	fstp   DWORD PTR [esp+0x178]
  505e37:	8d 94 24 40 01 00 00 	lea    edx,[esp+0x140]
  505e3e:	89 8c 24 70 01 00 00 	mov    DWORD PTR [esp+0x170],ecx
  505e45:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  505e48:	52                   	push   edx
  505e49:	e8 02 89 1b 00       	call   0x6be750
  505e4e:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  505e52:	8b 44 24 2c          	mov    eax,DWORD PTR [esp+0x2c]
  505e56:	83 c1 04             	add    ecx,0x4
  505e59:	48                   	dec    eax
  505e5a:	89 4c 24 34          	mov    DWORD PTR [esp+0x34],ecx
  505e5e:	89 44 24 2c          	mov    DWORD PTR [esp+0x2c],eax
  505e62:	0f 85 a8 fb ff ff    	jne    0x505a10
  505e68:	5f                   	pop    edi
  505e69:	5e                   	pop    esi
  505e6a:	b8 01 00 00 00       	mov    eax,0x1
  505e6f:	5b                   	pop    ebx
  505e70:	8b e5                	mov    esp,ebp
  505e72:	5d                   	pop    ebp
  505e73:	c3                   	ret
  505e74:	cc                   	int3
  505e75:	cc                   	int3
  505e76:	cc                   	int3
  505e77:	cc                   	int3
  505e78:	cc                   	int3
  505e79:	cc                   	int3
  505e7a:	cc                   	int3
  505e7b:	cc                   	int3
  505e7c:	cc                   	int3
  505e7d:	cc                   	int3
  505e7e:	cc                   	int3
  505e7f:	cc                   	int3
  505e80:	a1 18 29 8f 00       	mov    eax,ds:0x8f2918
  505e85:	83 ec 0c             	sub    esp,0xc
  505e88:	85 c0                	test   eax,eax
  505e8a:	0f 84 de 00 00 00    	je     0x505f6e
  505e90:	83 3d 90 5e 92 00 06 	cmp    DWORD PTR ds:0x925e90,0x6
  505e97:	0f 85 d1 00 00 00    	jne    0x505f6e
  505e9d:	53                   	push   ebx
  505e9e:	8b 5c 24 14          	mov    ebx,DWORD PTR [esp+0x14]
  505ea2:	8b 43 40             	mov    eax,DWORD PTR [ebx+0x40]
  505ea5:	57                   	push   edi
  505ea6:	83 c0 40             	add    eax,0x40
  505ea9:	50                   	push   eax
  505eaa:	b9 50 3b 9a 00       	mov    ecx,0x9a3b50
  505eaf:	e8 4c 6b 22 00       	call   0x72ca00
  505eb4:	8b f8                	mov    edi,eax
  505eb6:	85 ff                	test   edi,edi
  505eb8:	89 7c 24 0c          	mov    DWORD PTR [esp+0xc],edi
  505ebc:	0f 84 aa 00 00 00    	je     0x505f6c
  505ec2:	66 83 7f 10 00       	cmp    WORD PTR [edi+0x10],0x0
  505ec7:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  505ece:	00 
  505ecf:	0f 8e 97 00 00 00    	jle    0x505f6c
  505ed5:	55                   	push   ebp
  505ed6:	8b 6c 24 20          	mov    ebp,DWORD PTR [esp+0x20]
  505eda:	8d 47 12             	lea    eax,[edi+0x12]
  505edd:	56                   	push   esi
  505ede:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  505ee2:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  505ee6:	0f bf 11             	movsx  edx,WORD PTR [ecx]
  505ee9:	8b 04 95 b0 3b 9a 00 	mov    eax,DWORD PTR [edx*4+0x9a3bb0]
  505ef0:	85 c0                	test   eax,eax
  505ef2:	74 56                	je     0x505f4a
  505ef4:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  505ef7:	85 f6                	test   esi,esi
  505ef9:	74 4f                	je     0x505f4a
  505efb:	6a 00                	push   0x0
  505efd:	8d 46 40             	lea    eax,[esi+0x40]
  505f00:	50                   	push   eax
  505f01:	8d 4e 30             	lea    ecx,[esi+0x30]
  505f04:	51                   	push   ecx
  505f05:	8b cb                	mov    ecx,ebx
  505f07:	e8 a4 93 1c 00       	call   0x6cf2b0
  505f0c:	85 c0                	test   eax,eax
  505f0e:	74 3a                	je     0x505f4a
  505f10:	8d 7e 58             	lea    edi,[esi+0x58]
  505f13:	8b 37                	mov    esi,DWORD PTR [edi]
  505f15:	3b f7                	cmp    esi,edi
  505f17:	74 2d                	je     0x505f46
  505f19:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  505f20:	68 00 00 80 3f       	push   0x3f800000
  505f25:	6a 00                	push   0x0
  505f27:	6a 00                	push   0x0
  505f29:	55                   	push   ebp
  505f2a:	6a 00                	push   0x0
  505f2c:	68 00 00 80 3f       	push   0x3f800000
  505f31:	68 b0 7a 98 00       	push   0x987ab0
  505f36:	56                   	push   esi
  505f37:	53                   	push   ebx
  505f38:	e8 43 f4 ff ff       	call   0x505380
  505f3d:	8b 36                	mov    esi,DWORD PTR [esi]
  505f3f:	83 c4 24             	add    esp,0x24
  505f42:	3b f7                	cmp    esi,edi
  505f44:	75 da                	jne    0x505f20
  505f46:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  505f4a:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  505f4e:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  505f52:	83 c2 02             	add    edx,0x2
  505f55:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  505f59:	0f bf 57 10          	movsx  edx,WORD PTR [edi+0x10]
  505f5d:	40                   	inc    eax
  505f5e:	3b c2                	cmp    eax,edx
  505f60:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  505f64:	0f 8c 78 ff ff ff    	jl     0x505ee2
  505f6a:	5e                   	pop    esi
  505f6b:	5d                   	pop    ebp
  505f6c:	5f                   	pop    edi
  505f6d:	5b                   	pop    ebx
  505f6e:	83 c4 0c             	add    esp,0xc
  505f71:	c3                   	ret
  505f72:	cc                   	int3
  505f73:	cc                   	int3
  505f74:	cc                   	int3
  505f75:	cc                   	int3
  505f76:	cc                   	int3
  505f77:	cc                   	int3
  505f78:	cc                   	int3
  505f79:	cc                   	int3
  505f7a:	cc                   	int3
  505f7b:	cc                   	int3
  505f7c:	cc                   	int3
  505f7d:	cc                   	int3
  505f7e:	cc                   	int3
  505f7f:	cc                   	int3
  505f80:	6a ff                	push   0xffffffff
  505f82:	68 6b de 86 00       	push   0x86de6b
  505f87:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  505f8d:	50                   	push   eax
  505f8e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  505f95:	51                   	push   ecx
  505f96:	53                   	push   ebx
  505f97:	56                   	push   esi
  505f98:	8b f1                	mov    esi,ecx
  505f9a:	8d 56 44             	lea    edx,[esi+0x44]
  505f9d:	57                   	push   edi
  505f9e:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  505fa2:	89 12                	mov    DWORD PTR [edx],edx
  505fa4:	89 52 04             	mov    DWORD PTR [edx+0x4],edx
  505fa7:	33 c0                	xor    eax,eax
  505fa9:	b9 1c 00 00 00       	mov    ecx,0x1c
  505fae:	8b fe                	mov    edi,esi
  505fb0:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  505fb2:	89 12                	mov    DWORD PTR [edx],edx
  505fb4:	89 52 04             	mov    DWORD PTR [edx+0x4],edx
  505fb7:	8b ce                	mov    ecx,esi
  505fb9:	81 e9 e0 95 91 00    	sub    ecx,0x9195e0
  505fbf:	b8 93 24 49 92       	mov    eax,0x92492493
  505fc4:	f7 e9                	imul   ecx
  505fc6:	03 d1                	add    edx,ecx
  505fc8:	c1 fa 06             	sar    edx,0x6
  505fcb:	8b c2                	mov    eax,edx
  505fcd:	c1 e8 1f             	shr    eax,0x1f
  505fd0:	03 c2                	add    eax,edx
  505fd2:	33 db                	xor    ebx,ebx
  505fd4:	50                   	push   eax
  505fd5:	89 5c 24 1c          	mov    DWORD PTR [esp+0x1c],ebx
  505fd9:	c7 46 18 00 00 80 3f 	mov    DWORD PTR [esi+0x18],0x3f800000
  505fe0:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  505fe3:	e8 f8 89 1b 00       	call   0x6be9e0
  505fe8:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  505fec:	83 c4 04             	add    esp,0x4
  505fef:	89 06                	mov    DWORD PTR [esi],eax
  505ff1:	89 5e 64             	mov    DWORD PTR [esi+0x64],ebx
  505ff4:	89 5e 68             	mov    DWORD PTR [esi+0x68],ebx
  505ff7:	89 5e 6c             	mov    DWORD PTR [esi+0x6c],ebx
  505ffa:	5f                   	pop    edi
  505ffb:	c7 46 24 04 00 00 00 	mov    DWORD PTR [esi+0x24],0x4
  506002:	8b c6                	mov    eax,esi
  506004:	5e                   	pop    esi
  506005:	5b                   	pop    ebx
  506006:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50600d:	83 c4 10             	add    esp,0x10
  506010:	c3                   	ret
  506011:	cc                   	int3
  506012:	cc                   	int3
  506013:	cc                   	int3
  506014:	cc                   	int3
  506015:	cc                   	int3
  506016:	cc                   	int3
  506017:	cc                   	int3
  506018:	cc                   	int3
  506019:	cc                   	int3
  50601a:	cc                   	int3
  50601b:	cc                   	int3
  50601c:	cc                   	int3
  50601d:	cc                   	int3
  50601e:	cc                   	int3
  50601f:	cc                   	int3
  506020:	83 c1 44             	add    ecx,0x44
  506023:	e9 28 e3 ff ff       	jmp    0x504350
  506028:	cc                   	int3
  506029:	cc                   	int3
  50602a:	cc                   	int3
  50602b:	cc                   	int3
  50602c:	cc                   	int3
  50602d:	cc                   	int3
  50602e:	cc                   	int3
  50602f:	cc                   	int3
  506030:	56                   	push   esi
  506031:	8b f1                	mov    esi,ecx
  506033:	e8 d8 cc ff ff       	call   0x502d10
  506038:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  50603d:	74 0f                	je     0x50604e
  50603f:	a1 44 60 91 00       	mov    eax,ds:0x916044
  506044:	56                   	push   esi
  506045:	50                   	push   eax
  506046:	e8 55 dc f5 ff       	call   0x463ca0
  50604b:	83 c4 08             	add    esp,0x8
  50604e:	8b c6                	mov    eax,esi
  506050:	5e                   	pop    esi
  506051:	c2 04 00             	ret    0x4
  506054:	cc                   	int3
  506055:	cc                   	int3
  506056:	cc                   	int3
  506057:	cc                   	int3
  506058:	cc                   	int3
  506059:	cc                   	int3
  50605a:	cc                   	int3
  50605b:	cc                   	int3
  50605c:	cc                   	int3
  50605d:	cc                   	int3
  50605e:	cc                   	int3
  50605f:	cc                   	int3
  506060:	56                   	push   esi
  506061:	8b f1                	mov    esi,ecx
  506063:	e8 18 cf ff ff       	call   0x502f80
  506068:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  50606d:	74 0f                	je     0x50607e
  50606f:	a1 44 60 91 00       	mov    eax,ds:0x916044
  506074:	56                   	push   esi
  506075:	50                   	push   eax
  506076:	e8 25 dc f5 ff       	call   0x463ca0
  50607b:	83 c4 08             	add    esp,0x8
  50607e:	8b c6                	mov    eax,esi
  506080:	5e                   	pop    esi
  506081:	c2 04 00             	ret    0x4
  506084:	cc                   	int3
  506085:	cc                   	int3
  506086:	cc                   	int3
  506087:	cc                   	int3
  506088:	cc                   	int3
  506089:	cc                   	int3
  50608a:	cc                   	int3
  50608b:	cc                   	int3
  50608c:	cc                   	int3
  50608d:	cc                   	int3
  50608e:	cc                   	int3
  50608f:	cc                   	int3
  506090:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  506094:	56                   	push   esi
  506095:	33 f6                	xor    esi,esi
  506097:	85 c0                	test   eax,eax
  506099:	57                   	push   edi
  50609a:	8b f9                	mov    edi,ecx
  50609c:	7e 36                	jle    0x5060d4
  50609e:	53                   	push   ebx
  50609f:	8b 5c 24 14          	mov    ebx,DWORD PTR [esp+0x14]
  5060a3:	55                   	push   ebp
  5060a4:	8b 6c 24 14          	mov    ebp,DWORD PTR [esp+0x14]
  5060a8:	eb 06                	jmp    0x5060b0
  5060aa:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5060b0:	8b 47 14             	mov    eax,DWORD PTR [edi+0x14]
  5060b3:	8b 48 74             	mov    ecx,DWORD PTR [eax+0x74]
  5060b6:	8d 14 f1             	lea    edx,[ecx+esi*8]
  5060b9:	52                   	push   edx
  5060ba:	53                   	push   ebx
  5060bb:	55                   	push   ebp
  5060bc:	8b cf                	mov    ecx,edi
  5060be:	e8 7d cc ff ff       	call   0x502d40
  5060c3:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  5060c7:	46                   	inc    esi
  5060c8:	83 c3 20             	add    ebx,0x20
  5060cb:	83 c5 7c             	add    ebp,0x7c
  5060ce:	3b f0                	cmp    esi,eax
  5060d0:	7c de                	jl     0x5060b0
  5060d2:	5d                   	pop    ebp
  5060d3:	5b                   	pop    ebx
  5060d4:	5f                   	pop    edi
  5060d5:	5e                   	pop    esi
  5060d6:	c2 0c 00             	ret    0xc
  5060d9:	cc                   	int3
  5060da:	cc                   	int3
  5060db:	cc                   	int3
  5060dc:	cc                   	int3
  5060dd:	cc                   	int3
  5060de:	cc                   	int3
  5060df:	cc                   	int3
  5060e0:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  5060e4:	53                   	push   ebx
  5060e5:	55                   	push   ebp
  5060e6:	57                   	push   edi
  5060e7:	33 ed                	xor    ebp,ebp
  5060e9:	33 ff                	xor    edi,edi
  5060eb:	3b c5                	cmp    eax,ebp
  5060ed:	8b d9                	mov    ebx,ecx
  5060ef:	7e 78                	jle    0x506169
  5060f1:	56                   	push   esi
  5060f2:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  5060f6:	83 c6 24             	add    esi,0x24
  5060f9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506100:	8b 53 14             	mov    edx,DWORD PTR [ebx+0x14]
  506103:	8b 4a 74             	mov    ecx,DWORD PTR [edx+0x74]
  506106:	8d 04 f9             	lea    eax,[ecx+edi*8]
  506109:	3b c5                	cmp    eax,ebp
  50610b:	75 1f                	jne    0x50612c
  50610d:	3b d5                	cmp    edx,ebp
  50610f:	74 39                	je     0x50614a
  506111:	3b cd                	cmp    ecx,ebp
  506113:	74 35                	je     0x50614a
  506115:	8b 43 18             	mov    eax,DWORD PTR [ebx+0x18]
  506118:	6a 08                	push   0x8
  50611a:	55                   	push   ebp
  50611b:	50                   	push   eax
  50611c:	51                   	push   ecx
  50611d:	8b 0e                	mov    ecx,DWORD PTR [esi]
  50611f:	51                   	push   ecx
  506120:	e8 eb 50 ff ff       	call   0x4fb210
  506125:	83 c4 14             	add    esp,0x14
  506128:	3b c5                	cmp    eax,ebp
  50612a:	74 1e                	je     0x50614a
  50612c:	89 68 04             	mov    DWORD PTR [eax+0x4],ebp
  50612f:	8b 06                	mov    eax,DWORD PTR [esi]
  506131:	8b 15 d8 a0 91 00    	mov    edx,DWORD PTR ds:0x91a0d8
  506137:	25 ff 1f 00 00       	and    eax,0x1fff
  50613c:	4a                   	dec    edx
  50613d:	05 dc a0 91 00       	add    eax,0x91a0dc
  506142:	89 15 d8 a0 91 00    	mov    DWORD PTR ds:0x91a0d8,edx
  506148:	fe 08                	dec    BYTE PTR [eax]
  50614a:	a1 40 60 91 00       	mov    eax,ds:0x916040
  50614f:	8d 56 dc             	lea    edx,[esi-0x24]
  506152:	3b d0                	cmp    edx,eax
  506154:	75 06                	jne    0x50615c
  506156:	89 2d 40 60 91 00    	mov    DWORD PTR ds:0x916040,ebp
  50615c:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  506160:	47                   	inc    edi
  506161:	83 c6 7c             	add    esi,0x7c
  506164:	3b f8                	cmp    edi,eax
  506166:	7c 98                	jl     0x506100
  506168:	5e                   	pop    esi
  506169:	5f                   	pop    edi
  50616a:	5d                   	pop    ebp
  50616b:	5b                   	pop    ebx
  50616c:	c2 0c 00             	ret    0xc
  50616f:	cc                   	int3
  506170:	56                   	push   esi
  506171:	6a 7c                	push   0x7c
  506173:	e8 58 c9 14 00       	call   0x652ad0
  506178:	6a 20                	push   0x20
  50617a:	8b f0                	mov    esi,eax
  50617c:	e8 4f c9 14 00       	call   0x652ad0
  506181:	33 c9                	xor    ecx,ecx
  506183:	83 c4 08             	add    esp,0x8
  506186:	3b c1                	cmp    eax,ecx
  506188:	74 1e                	je     0x5061a8
  50618a:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50618d:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  506190:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  506193:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  506196:	89 48 18             	mov    DWORD PTR [eax+0x18],ecx
  506199:	89 48 1c             	mov    DWORD PTR [eax+0x1c],ecx
  50619c:	50                   	push   eax
  50619d:	8b ce                	mov    ecx,esi
  50619f:	e8 cc 8b 1b 00       	call   0x6bed70
  5061a4:	8b c6                	mov    eax,esi
  5061a6:	5e                   	pop    esi
  5061a7:	c3                   	ret
  5061a8:	33 c0                	xor    eax,eax
  5061aa:	50                   	push   eax
  5061ab:	8b ce                	mov    ecx,esi
  5061ad:	e8 be 8b 1b 00       	call   0x6bed70
  5061b2:	8b c6                	mov    eax,esi
  5061b4:	5e                   	pop    esi
  5061b5:	c3                   	ret
  5061b6:	cc                   	int3
  5061b7:	cc                   	int3
  5061b8:	cc                   	int3
  5061b9:	cc                   	int3
  5061ba:	cc                   	int3
  5061bb:	cc                   	int3
  5061bc:	cc                   	int3
  5061bd:	cc                   	int3
  5061be:	cc                   	int3
  5061bf:	cc                   	int3
  5061c0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5061c5:	56                   	push   esi
  5061c6:	8b f1                	mov    esi,ecx
  5061c8:	74 09                	je     0x5061d3
  5061ca:	56                   	push   esi
  5061cb:	e8 30 c9 14 00       	call   0x652b00
  5061d0:	83 c4 04             	add    esp,0x4
  5061d3:	8b c6                	mov    eax,esi
  5061d5:	5e                   	pop    esi
  5061d6:	c2 04 00             	ret    0x4
  5061d9:	cc                   	int3
  5061da:	cc                   	int3
  5061db:	cc                   	int3
  5061dc:	cc                   	int3
  5061dd:	cc                   	int3
  5061de:	cc                   	int3
  5061df:	cc                   	int3
  5061e0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5061e5:	56                   	push   esi
  5061e6:	8b f1                	mov    esi,ecx
  5061e8:	74 09                	je     0x5061f3
  5061ea:	56                   	push   esi
  5061eb:	e8 10 c9 14 00       	call   0x652b00
  5061f0:	83 c4 04             	add    esp,0x4
  5061f3:	8b c6                	mov    eax,esi
  5061f5:	5e                   	pop    esi
  5061f6:	c2 04 00             	ret    0x4
  5061f9:	cc                   	int3
  5061fa:	cc                   	int3
  5061fb:	cc                   	int3
  5061fc:	cc                   	int3
  5061fd:	cc                   	int3
  5061fe:	cc                   	int3
  5061ff:	cc                   	int3
  506200:	8b 0d f8 73 91 00    	mov    ecx,DWORD PTR ds:0x9173f8
  506206:	81 f9 f8 73 91 00    	cmp    ecx,0x9173f8
  50620c:	56                   	push   esi
  50620d:	74 29                	je     0x506238
  50620f:	90                   	nop
  506210:	85 c9                	test   ecx,ecx
  506212:	8b f1                	mov    esi,ecx
  506214:	74 1a                	je     0x506230
  506216:	e8 f5 ca ff ff       	call   0x502d10
  50621b:	a1 44 60 91 00       	mov    eax,ds:0x916044
  506220:	56                   	push   esi
  506221:	50                   	push   eax
  506222:	e8 79 da f5 ff       	call   0x463ca0
  506227:	8b 0d f8 73 91 00    	mov    ecx,DWORD PTR ds:0x9173f8
  50622d:	83 c4 08             	add    esp,0x8
  506230:	81 f9 f8 73 91 00    	cmp    ecx,0x9173f8
  506236:	75 d8                	jne    0x506210
  506238:	8b 0d 60 c1 91 00    	mov    ecx,DWORD PTR ds:0x91c160
  50623e:	81 f9 60 c1 91 00    	cmp    ecx,0x91c160
  506244:	74 29                	je     0x50626f
  506246:	85 c9                	test   ecx,ecx
  506248:	8b f1                	mov    esi,ecx
  50624a:	74 1b                	je     0x506267
  50624c:	e8 2f cd ff ff       	call   0x502f80
  506251:	8b 0d 44 60 91 00    	mov    ecx,DWORD PTR ds:0x916044
  506257:	56                   	push   esi
  506258:	51                   	push   ecx
  506259:	e8 42 da f5 ff       	call   0x463ca0
  50625e:	8b 0d 60 c1 91 00    	mov    ecx,DWORD PTR ds:0x91c160
  506264:	83 c4 08             	add    esp,0x8
  506267:	81 f9 60 c1 91 00    	cmp    ecx,0x91c160
  50626d:	75 d7                	jne    0x506246
  50626f:	5e                   	pop    esi
  506270:	c3                   	ret
  506271:	cc                   	int3
  506272:	cc                   	int3
  506273:	cc                   	int3
  506274:	cc                   	int3
  506275:	cc                   	int3
  506276:	cc                   	int3
  506277:	cc                   	int3
  506278:	cc                   	int3
  506279:	cc                   	int3
  50627a:	cc                   	int3
  50627b:	cc                   	int3
  50627c:	cc                   	int3
  50627d:	cc                   	int3
  50627e:	cc                   	int3
  50627f:	cc                   	int3
  506280:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  506285:	56                   	push   esi
  506286:	8b f1                	mov    esi,ecx
  506288:	74 0f                	je     0x506299
  50628a:	a1 60 60 91 00       	mov    eax,ds:0x916060
  50628f:	56                   	push   esi
  506290:	50                   	push   eax
  506291:	e8 0a da f5 ff       	call   0x463ca0
  506296:	83 c4 08             	add    esp,0x8
  506299:	8b c6                	mov    eax,esi
  50629b:	5e                   	pop    esi
  50629c:	c2 04 00             	ret    0x4
  50629f:	cc                   	int3
  5062a0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5062a2:	8b 08                	mov    ecx,DWORD PTR [eax]
  5062a4:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  5062a7:	89 0a                	mov    DWORD PTR [edx],ecx
  5062a9:	50                   	push   eax
  5062aa:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5062ad:	e8 8e 01 f6 ff       	call   0x466440
  5062b2:	59                   	pop    ecx
  5062b3:	c3                   	ret
  5062b4:	cc                   	int3
  5062b5:	cc                   	int3
  5062b6:	cc                   	int3
  5062b7:	cc                   	int3
  5062b8:	cc                   	int3
  5062b9:	cc                   	int3
  5062ba:	cc                   	int3
  5062bb:	cc                   	int3
  5062bc:	cc                   	int3
  5062bd:	cc                   	int3
  5062be:	cc                   	int3
  5062bf:	cc                   	int3
  5062c0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5062c4:	8b 08                	mov    ecx,DWORD PTR [eax]
  5062c6:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  5062c9:	89 0a                	mov    DWORD PTR [edx],ecx
  5062cb:	50                   	push   eax
  5062cc:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5062cf:	e8 6c 01 f6 ff       	call   0x466440
  5062d4:	59                   	pop    ecx
  5062d5:	c2 04 00             	ret    0x4
  5062d8:	cc                   	int3
  5062d9:	cc                   	int3
  5062da:	cc                   	int3
  5062db:	cc                   	int3
  5062dc:	cc                   	int3
  5062dd:	cc                   	int3
  5062de:	cc                   	int3
  5062df:	cc                   	int3
  5062e0:	8b 01                	mov    eax,DWORD PTR [ecx]
  5062e2:	8b 08                	mov    ecx,DWORD PTR [eax]
  5062e4:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  5062e7:	89 0a                	mov    DWORD PTR [edx],ecx
  5062e9:	50                   	push   eax
  5062ea:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5062ed:	e8 4e 01 f6 ff       	call   0x466440
  5062f2:	59                   	pop    ecx
  5062f3:	c3                   	ret
  5062f4:	cc                   	int3
  5062f5:	cc                   	int3
  5062f6:	cc                   	int3
  5062f7:	cc                   	int3
  5062f8:	cc                   	int3
  5062f9:	cc                   	int3
  5062fa:	cc                   	int3
  5062fb:	cc                   	int3
  5062fc:	cc                   	int3
  5062fd:	cc                   	int3
  5062fe:	cc                   	int3
  5062ff:	cc                   	int3
  506300:	56                   	push   esi
  506301:	8b f1                	mov    esi,ecx
  506303:	8b 06                	mov    eax,DWORD PTR [esi]
  506305:	3b c6                	cmp    eax,esi
  506307:	74 26                	je     0x50632f
  506309:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506310:	8b 08                	mov    ecx,DWORD PTR [eax]
  506312:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506315:	6a 00                	push   0x0
  506317:	89 0a                	mov    DWORD PTR [edx],ecx
  506319:	6a 30                	push   0x30
  50631b:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50631e:	50                   	push   eax
  50631f:	b9 30 5b 92 00       	mov    ecx,0x925b30
  506324:	e8 47 a0 0c 00       	call   0x5d0370
  506329:	8b 06                	mov    eax,DWORD PTR [esi]
  50632b:	3b c6                	cmp    eax,esi
  50632d:	75 e1                	jne    0x506310
  50632f:	5e                   	pop    esi
  506330:	c3                   	ret
  506331:	cc                   	int3
  506332:	cc                   	int3
  506333:	cc                   	int3
  506334:	cc                   	int3
  506335:	cc                   	int3
  506336:	cc                   	int3
  506337:	cc                   	int3
  506338:	cc                   	int3
  506339:	cc                   	int3
  50633a:	cc                   	int3
  50633b:	cc                   	int3
  50633c:	cc                   	int3
  50633d:	cc                   	int3
  50633e:	cc                   	int3
  50633f:	cc                   	int3
  506340:	56                   	push   esi
  506341:	8b f1                	mov    esi,ecx
  506343:	8b 06                	mov    eax,DWORD PTR [esi]
  506345:	3b c6                	cmp    eax,esi
  506347:	74 26                	je     0x50636f
  506349:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506350:	8b 08                	mov    ecx,DWORD PTR [eax]
  506352:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506355:	89 0a                	mov    DWORD PTR [edx],ecx
  506357:	50                   	push   eax
  506358:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50635b:	a1 b0 5f 91 00       	mov    eax,ds:0x915fb0
  506360:	50                   	push   eax
  506361:	e8 3a d9 f5 ff       	call   0x463ca0
  506366:	8b 06                	mov    eax,DWORD PTR [esi]
  506368:	83 c4 08             	add    esp,0x8
  50636b:	3b c6                	cmp    eax,esi
  50636d:	75 e1                	jne    0x506350
  50636f:	5e                   	pop    esi
  506370:	c3                   	ret
  506371:	cc                   	int3
  506372:	cc                   	int3
  506373:	cc                   	int3
  506374:	cc                   	int3
  506375:	cc                   	int3
  506376:	cc                   	int3
  506377:	cc                   	int3
  506378:	cc                   	int3
  506379:	cc                   	int3
  50637a:	cc                   	int3
  50637b:	cc                   	int3
  50637c:	cc                   	int3
  50637d:	cc                   	int3
  50637e:	cc                   	int3
  50637f:	cc                   	int3
  506380:	56                   	push   esi
  506381:	8b f1                	mov    esi,ecx
  506383:	8b 06                	mov    eax,DWORD PTR [esi]
  506385:	3b c6                	cmp    eax,esi
  506387:	74 26                	je     0x5063af
  506389:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506390:	83 c0 fc             	add    eax,0xfffffffc
  506393:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  506396:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  506399:	89 0a                	mov    DWORD PTR [edx],ecx
  50639b:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50639e:	74 09                	je     0x5063a9
  5063a0:	50                   	push   eax
  5063a1:	e8 5a c7 14 00       	call   0x652b00
  5063a6:	83 c4 04             	add    esp,0x4
  5063a9:	8b 06                	mov    eax,DWORD PTR [esi]
  5063ab:	3b c6                	cmp    eax,esi
  5063ad:	75 e1                	jne    0x506390
  5063af:	5e                   	pop    esi
  5063b0:	c3                   	ret
  5063b1:	cc                   	int3
  5063b2:	cc                   	int3
  5063b3:	cc                   	int3
  5063b4:	cc                   	int3
  5063b5:	cc                   	int3
  5063b6:	cc                   	int3
  5063b7:	cc                   	int3
  5063b8:	cc                   	int3
  5063b9:	cc                   	int3
  5063ba:	cc                   	int3
  5063bb:	cc                   	int3
  5063bc:	cc                   	int3
  5063bd:	cc                   	int3
  5063be:	cc                   	int3
  5063bf:	cc                   	int3
  5063c0:	56                   	push   esi
  5063c1:	57                   	push   edi
  5063c2:	8b f9                	mov    edi,ecx
  5063c4:	8b 37                	mov    esi,DWORD PTR [edi]
  5063c6:	3b f7                	cmp    esi,edi
  5063c8:	74 2c                	je     0x5063f6
  5063ca:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5063d0:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  5063d3:	8b 06                	mov    eax,DWORD PTR [esi]
  5063d5:	89 01                	mov    DWORD PTR [ecx],eax
  5063d7:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5063da:	8b ce                	mov    ecx,esi
  5063dc:	e8 2f c9 ff ff       	call   0x502d10
  5063e1:	a1 44 60 91 00       	mov    eax,ds:0x916044
  5063e6:	56                   	push   esi
  5063e7:	50                   	push   eax
  5063e8:	e8 b3 d8 f5 ff       	call   0x463ca0
  5063ed:	8b 37                	mov    esi,DWORD PTR [edi]
  5063ef:	83 c4 08             	add    esp,0x8
  5063f2:	3b f7                	cmp    esi,edi
  5063f4:	75 da                	jne    0x5063d0
  5063f6:	5f                   	pop    edi
  5063f7:	5e                   	pop    esi
  5063f8:	c3                   	ret
  5063f9:	cc                   	int3
  5063fa:	cc                   	int3
  5063fb:	cc                   	int3
  5063fc:	cc                   	int3
  5063fd:	cc                   	int3
  5063fe:	cc                   	int3
  5063ff:	cc                   	int3
  506400:	56                   	push   esi
  506401:	57                   	push   edi
  506402:	8b f9                	mov    edi,ecx
  506404:	8b 37                	mov    esi,DWORD PTR [edi]
  506406:	3b f7                	cmp    esi,edi
  506408:	74 2c                	je     0x506436
  50640a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  506410:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  506413:	8b 06                	mov    eax,DWORD PTR [esi]
  506415:	89 01                	mov    DWORD PTR [ecx],eax
  506417:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50641a:	8b ce                	mov    ecx,esi
  50641c:	e8 5f cb ff ff       	call   0x502f80
  506421:	a1 44 60 91 00       	mov    eax,ds:0x916044
  506426:	56                   	push   esi
  506427:	50                   	push   eax
  506428:	e8 73 d8 f5 ff       	call   0x463ca0
  50642d:	8b 37                	mov    esi,DWORD PTR [edi]
  50642f:	83 c4 08             	add    esp,0x8
  506432:	3b f7                	cmp    esi,edi
  506434:	75 da                	jne    0x506410
  506436:	5f                   	pop    edi
  506437:	5e                   	pop    esi
  506438:	c3                   	ret
  506439:	cc                   	int3
  50643a:	cc                   	int3
  50643b:	cc                   	int3
  50643c:	cc                   	int3
  50643d:	cc                   	int3
  50643e:	cc                   	int3
  50643f:	cc                   	int3
  506440:	56                   	push   esi
  506441:	8b f1                	mov    esi,ecx
  506443:	8b 06                	mov    eax,DWORD PTR [esi]
  506445:	3b c6                	cmp    eax,esi
  506447:	74 26                	je     0x50646f
  506449:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506450:	8b 08                	mov    ecx,DWORD PTR [eax]
  506452:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506455:	89 0a                	mov    DWORD PTR [edx],ecx
  506457:	50                   	push   eax
  506458:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50645b:	a1 60 60 91 00       	mov    eax,ds:0x916060
  506460:	50                   	push   eax
  506461:	e8 3a d8 f5 ff       	call   0x463ca0
  506466:	8b 06                	mov    eax,DWORD PTR [esi]
  506468:	83 c4 08             	add    esp,0x8
  50646b:	3b c6                	cmp    eax,esi
  50646d:	75 e1                	jne    0x506450
  50646f:	5e                   	pop    esi
  506470:	c3                   	ret
  506471:	cc                   	int3
  506472:	cc                   	int3
  506473:	cc                   	int3
  506474:	cc                   	int3
  506475:	cc                   	int3
  506476:	cc                   	int3
  506477:	cc                   	int3
  506478:	cc                   	int3
  506479:	cc                   	int3
  50647a:	cc                   	int3
  50647b:	cc                   	int3
  50647c:	cc                   	int3
  50647d:	cc                   	int3
  50647e:	cc                   	int3
  50647f:	cc                   	int3
  506480:	56                   	push   esi
  506481:	8b f1                	mov    esi,ecx
  506483:	8b 06                	mov    eax,DWORD PTR [esi]
  506485:	3b c6                	cmp    eax,esi
  506487:	74 26                	je     0x5064af
  506489:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506490:	8b 08                	mov    ecx,DWORD PTR [eax]
  506492:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506495:	89 0a                	mov    DWORD PTR [edx],ecx
  506497:	50                   	push   eax
  506498:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50649b:	a1 60 60 91 00       	mov    eax,ds:0x916060
  5064a0:	50                   	push   eax
  5064a1:	e8 fa d7 f5 ff       	call   0x463ca0
  5064a6:	8b 06                	mov    eax,DWORD PTR [esi]
  5064a8:	83 c4 08             	add    esp,0x8
  5064ab:	3b c6                	cmp    eax,esi
  5064ad:	75 e1                	jne    0x506490
  5064af:	5e                   	pop    esi
  5064b0:	c3                   	ret
  5064b1:	cc                   	int3
  5064b2:	cc                   	int3
  5064b3:	cc                   	int3
  5064b4:	cc                   	int3
  5064b5:	cc                   	int3
  5064b6:	cc                   	int3
  5064b7:	cc                   	int3
  5064b8:	cc                   	int3
  5064b9:	cc                   	int3
  5064ba:	cc                   	int3
  5064bb:	cc                   	int3
  5064bc:	cc                   	int3
  5064bd:	cc                   	int3
  5064be:	cc                   	int3
  5064bf:	cc                   	int3
  5064c0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5064c3:	8b 08                	mov    ecx,DWORD PTR [eax]
  5064c5:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5064c9:	89 08                	mov    DWORD PTR [eax],ecx
  5064cb:	c2 04 00             	ret    0x4
  5064ce:	cc                   	int3
  5064cf:	cc                   	int3
  5064d0:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  5064d3:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5064d7:	89 08                	mov    DWORD PTR [eax],ecx
  5064d9:	c2 04 00             	ret    0x4
  5064dc:	cc                   	int3
  5064dd:	cc                   	int3
  5064de:	cc                   	int3
  5064df:	cc                   	int3
  5064e0:	56                   	push   esi
  5064e1:	8b f1                	mov    esi,ecx
  5064e3:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5064e6:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5064e9:	51                   	push   ecx
  5064ea:	8b ce                	mov    ecx,esi
  5064ec:	e8 6f e0 ff ff       	call   0x504560
  5064f1:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5064f4:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  5064f7:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5064fa:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  506501:	89 00                	mov    DWORD PTR [eax],eax
  506503:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  506506:	89 76 08             	mov    DWORD PTR [esi+0x8],esi
  506509:	5e                   	pop    esi
  50650a:	c3                   	ret
  50650b:	cc                   	int3
  50650c:	cc                   	int3
  50650d:	cc                   	int3
  50650e:	cc                   	int3
  50650f:	cc                   	int3
  506510:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  506513:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  506517:	89 08                	mov    DWORD PTR [eax],ecx
  506519:	c2 04 00             	ret    0x4
  50651c:	cc                   	int3
  50651d:	cc                   	int3
  50651e:	cc                   	int3
  50651f:	cc                   	int3
  506520:	56                   	push   esi
  506521:	8b f1                	mov    esi,ecx
  506523:	8b 06                	mov    eax,DWORD PTR [esi]
  506525:	3b c6                	cmp    eax,esi
  506527:	74 20                	je     0x506549
  506529:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506530:	8b 08                	mov    ecx,DWORD PTR [eax]
  506532:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506535:	89 0a                	mov    DWORD PTR [edx],ecx
  506537:	50                   	push   eax
  506538:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50653b:	e8 c0 c5 14 00       	call   0x652b00
  506540:	8b 06                	mov    eax,DWORD PTR [esi]
  506542:	83 c4 04             	add    esp,0x4
  506545:	3b c6                	cmp    eax,esi
  506547:	75 e7                	jne    0x506530
  506549:	5e                   	pop    esi
  50654a:	c3                   	ret
  50654b:	cc                   	int3
  50654c:	cc                   	int3
  50654d:	cc                   	int3
  50654e:	cc                   	int3
  50654f:	cc                   	int3
  506550:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  506553:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  506557:	89 08                	mov    DWORD PTR [eax],ecx
  506559:	c2 04 00             	ret    0x4
  50655c:	cc                   	int3
  50655d:	cc                   	int3
  50655e:	cc                   	int3
  50655f:	cc                   	int3
  506560:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  506563:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  506567:	89 08                	mov    DWORD PTR [eax],ecx
  506569:	c2 04 00             	ret    0x4
  50656c:	cc                   	int3
  50656d:	cc                   	int3
  50656e:	cc                   	int3
  50656f:	cc                   	int3
  506570:	8b 01                	mov    eax,DWORD PTR [ecx]
  506572:	83 c0 0c             	add    eax,0xc
  506575:	c3                   	ret
  506576:	cc                   	int3
  506577:	cc                   	int3
  506578:	cc                   	int3
  506579:	cc                   	int3
  50657a:	cc                   	int3
  50657b:	cc                   	int3
  50657c:	cc                   	int3
  50657d:	cc                   	int3
  50657e:	cc                   	int3
  50657f:	cc                   	int3
  506580:	8b 01                	mov    eax,DWORD PTR [ecx]
  506582:	83 c0 0c             	add    eax,0xc
  506585:	c3                   	ret
  506586:	cc                   	int3
  506587:	cc                   	int3
  506588:	cc                   	int3
  506589:	cc                   	int3
  50658a:	cc                   	int3
  50658b:	cc                   	int3
  50658c:	cc                   	int3
  50658d:	cc                   	int3
  50658e:	cc                   	int3
  50658f:	cc                   	int3
  506590:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  506595:	56                   	push   esi
  506596:	8b f1                	mov    esi,ecx
  506598:	74 09                	je     0x5065a3
  50659a:	56                   	push   esi
  50659b:	e8 60 c5 14 00       	call   0x652b00
  5065a0:	83 c4 04             	add    esp,0x4
  5065a3:	8b c6                	mov    eax,esi
  5065a5:	5e                   	pop    esi
  5065a6:	c2 04 00             	ret    0x4
  5065a9:	cc                   	int3
  5065aa:	cc                   	int3
  5065ab:	cc                   	int3
  5065ac:	cc                   	int3
  5065ad:	cc                   	int3
  5065ae:	cc                   	int3
  5065af:	cc                   	int3
  5065b0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5065b5:	56                   	push   esi
  5065b6:	8b f1                	mov    esi,ecx
  5065b8:	74 09                	je     0x5065c3
  5065ba:	56                   	push   esi
  5065bb:	e8 40 c5 14 00       	call   0x652b00
  5065c0:	83 c4 04             	add    esp,0x4
  5065c3:	8b c6                	mov    eax,esi
  5065c5:	5e                   	pop    esi
  5065c6:	c2 04 00             	ret    0x4
  5065c9:	cc                   	int3
  5065ca:	cc                   	int3
  5065cb:	cc                   	int3
  5065cc:	cc                   	int3
  5065cd:	cc                   	int3
  5065ce:	cc                   	int3
  5065cf:	cc                   	int3
  5065d0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5065d5:	56                   	push   esi
  5065d6:	8b f1                	mov    esi,ecx
  5065d8:	74 09                	je     0x5065e3
  5065da:	56                   	push   esi
  5065db:	e8 20 c5 14 00       	call   0x652b00
  5065e0:	83 c4 04             	add    esp,0x4
  5065e3:	8b c6                	mov    eax,esi
  5065e5:	5e                   	pop    esi
  5065e6:	c2 04 00             	ret    0x4
  5065e9:	cc                   	int3
  5065ea:	cc                   	int3
  5065eb:	cc                   	int3
  5065ec:	cc                   	int3
  5065ed:	cc                   	int3
  5065ee:	cc                   	int3
  5065ef:	cc                   	int3
  5065f0:	f6 44 24 04 01       	test   BYTE PTR [esp+0x4],0x1
  5065f5:	56                   	push   esi
  5065f6:	8b f1                	mov    esi,ecx
  5065f8:	74 09                	je     0x506603
  5065fa:	56                   	push   esi
  5065fb:	e8 00 c5 14 00       	call   0x652b00
  506600:	83 c4 04             	add    esp,0x4
  506603:	8b c6                	mov    eax,esi
  506605:	5e                   	pop    esi
  506606:	c2 04 00             	ret    0x4
  506609:	cc                   	int3
  50660a:	cc                   	int3
  50660b:	cc                   	int3
  50660c:	cc                   	int3
  50660d:	cc                   	int3
  50660e:	cc                   	int3
  50660f:	cc                   	int3
  506610:	c3                   	ret
  506611:	cc                   	int3
  506612:	cc                   	int3
  506613:	cc                   	int3
  506614:	cc                   	int3
  506615:	cc                   	int3
  506616:	cc                   	int3
  506617:	cc                   	int3
  506618:	cc                   	int3
  506619:	cc                   	int3
  50661a:	cc                   	int3
  50661b:	cc                   	int3
  50661c:	cc                   	int3
  50661d:	cc                   	int3
  50661e:	cc                   	int3
  50661f:	cc                   	int3
  506620:	c3                   	ret
  506621:	cc                   	int3
  506622:	cc                   	int3
  506623:	cc                   	int3
  506624:	cc                   	int3
  506625:	cc                   	int3
  506626:	cc                   	int3
  506627:	cc                   	int3
  506628:	cc                   	int3
  506629:	cc                   	int3
  50662a:	cc                   	int3
  50662b:	cc                   	int3
  50662c:	cc                   	int3
  50662d:	cc                   	int3
  50662e:	cc                   	int3
  50662f:	cc                   	int3
  506630:	56                   	push   esi
  506631:	8b f1                	mov    esi,ecx
  506633:	8b 06                	mov    eax,DWORD PTR [esi]
  506635:	3b c6                	cmp    eax,esi
  506637:	74 20                	je     0x506659
  506639:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506640:	8b 08                	mov    ecx,DWORD PTR [eax]
  506642:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506645:	89 0a                	mov    DWORD PTR [edx],ecx
  506647:	50                   	push   eax
  506648:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50664b:	e8 f0 fd f5 ff       	call   0x466440
  506650:	8b 06                	mov    eax,DWORD PTR [esi]
  506652:	83 c4 04             	add    esp,0x4
  506655:	3b c6                	cmp    eax,esi
  506657:	75 e7                	jne    0x506640
  506659:	5e                   	pop    esi
  50665a:	c3                   	ret
  50665b:	cc                   	int3
  50665c:	cc                   	int3
  50665d:	cc                   	int3
  50665e:	cc                   	int3
  50665f:	cc                   	int3
  506660:	56                   	push   esi
  506661:	8b f1                	mov    esi,ecx
  506663:	8b 06                	mov    eax,DWORD PTR [esi]
  506665:	3b c6                	cmp    eax,esi
  506667:	74 20                	je     0x506689
  506669:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506670:	8b 08                	mov    ecx,DWORD PTR [eax]
  506672:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506675:	89 0a                	mov    DWORD PTR [edx],ecx
  506677:	50                   	push   eax
  506678:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50667b:	e8 c0 fd f5 ff       	call   0x466440
  506680:	8b 06                	mov    eax,DWORD PTR [esi]
  506682:	83 c4 04             	add    esp,0x4
  506685:	3b c6                	cmp    eax,esi
  506687:	75 e7                	jne    0x506670
  506689:	5e                   	pop    esi
  50668a:	c3                   	ret
  50668b:	cc                   	int3
  50668c:	cc                   	int3
  50668d:	cc                   	int3
  50668e:	cc                   	int3
  50668f:	cc                   	int3
  506690:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  506693:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  506696:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  506699:	84 d2                	test   dl,dl
  50669b:	75 1d                	jne    0x5066ba
  50669d:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5066a1:	8b 12                	mov    edx,DWORD PTR [edx]
  5066a3:	53                   	push   ebx
  5066a4:	39 50 0c             	cmp    DWORD PTR [eax+0xc],edx
  5066a7:	73 05                	jae    0x5066ae
  5066a9:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  5066ac:	eb 04                	jmp    0x5066b2
  5066ae:	8b c8                	mov    ecx,eax
  5066b0:	8b 00                	mov    eax,DWORD PTR [eax]
  5066b2:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5066b5:	84 db                	test   bl,bl
  5066b7:	74 eb                	je     0x5066a4
  5066b9:	5b                   	pop    ebx
  5066ba:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5066be:	89 08                	mov    DWORD PTR [eax],ecx
  5066c0:	c2 08 00             	ret    0x8
  5066c3:	cc                   	int3
  5066c4:	cc                   	int3
  5066c5:	cc                   	int3
  5066c6:	cc                   	int3
  5066c7:	cc                   	int3
  5066c8:	cc                   	int3
  5066c9:	cc                   	int3
  5066ca:	cc                   	int3
  5066cb:	cc                   	int3
  5066cc:	cc                   	int3
  5066cd:	cc                   	int3
  5066ce:	cc                   	int3
  5066cf:	cc                   	int3
  5066d0:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  5066d3:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  5066d6:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  5066d9:	84 d2                	test   dl,dl
  5066db:	75 1d                	jne    0x5066fa
  5066dd:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5066e1:	8b 12                	mov    edx,DWORD PTR [edx]
  5066e3:	53                   	push   ebx
  5066e4:	39 50 0c             	cmp    DWORD PTR [eax+0xc],edx
  5066e7:	73 05                	jae    0x5066ee
  5066e9:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  5066ec:	eb 04                	jmp    0x5066f2
  5066ee:	8b c8                	mov    ecx,eax
  5066f0:	8b 00                	mov    eax,DWORD PTR [eax]
  5066f2:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5066f5:	84 db                	test   bl,bl
  5066f7:	74 eb                	je     0x5066e4
  5066f9:	5b                   	pop    ebx
  5066fa:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5066fe:	89 08                	mov    DWORD PTR [eax],ecx
  506700:	c2 08 00             	ret    0x8
  506703:	cc                   	int3
  506704:	cc                   	int3
  506705:	cc                   	int3
  506706:	cc                   	int3
  506707:	cc                   	int3
  506708:	cc                   	int3
  506709:	cc                   	int3
  50670a:	cc                   	int3
  50670b:	cc                   	int3
  50670c:	cc                   	int3
  50670d:	cc                   	int3
  50670e:	cc                   	int3
  50670f:	cc                   	int3
  506710:	56                   	push   esi
  506711:	8b f1                	mov    esi,ecx
  506713:	e8 d8 e0 ff ff       	call   0x5047f0
  506718:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50671b:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  50671f:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  506722:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  506725:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  506728:	89 00                	mov    DWORD PTR [eax],eax
  50672a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50672d:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  506730:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  506737:	5e                   	pop    esi
  506738:	c3                   	ret
  506739:	cc                   	int3
  50673a:	cc                   	int3
  50673b:	cc                   	int3
  50673c:	cc                   	int3
  50673d:	cc                   	int3
  50673e:	cc                   	int3
  50673f:	cc                   	int3
  506740:	56                   	push   esi
  506741:	8b f1                	mov    esi,ecx
  506743:	e8 a8 e1 ff ff       	call   0x5048f0
  506748:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50674b:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  50674f:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  506752:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  506755:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  506758:	89 00                	mov    DWORD PTR [eax],eax
  50675a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50675d:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  506760:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  506767:	5e                   	pop    esi
  506768:	c3                   	ret
  506769:	cc                   	int3
  50676a:	cc                   	int3
  50676b:	cc                   	int3
  50676c:	cc                   	int3
  50676d:	cc                   	int3
  50676e:	cc                   	int3
  50676f:	cc                   	int3
  506770:	56                   	push   esi
  506771:	8b f1                	mov    esi,ecx
  506773:	e8 a8 9e ff ff       	call   0x500620
  506778:	8b c6                	mov    eax,esi
  50677a:	5e                   	pop    esi
  50677b:	c3                   	ret
  50677c:	cc                   	int3
  50677d:	cc                   	int3
  50677e:	cc                   	int3
  50677f:	cc                   	int3
  506780:	56                   	push   esi
  506781:	8b f1                	mov    esi,ecx
  506783:	e8 08 e2 ff ff       	call   0x504990
  506788:	8b c6                	mov    eax,esi
  50678a:	5e                   	pop    esi
  50678b:	c3                   	ret
  50678c:	cc                   	int3
  50678d:	cc                   	int3
  50678e:	cc                   	int3
  50678f:	cc                   	int3
  506790:	56                   	push   esi
  506791:	8b f1                	mov    esi,ecx
  506793:	e8 48 9f ff ff       	call   0x5006e0
  506798:	8b c6                	mov    eax,esi
  50679a:	5e                   	pop    esi
  50679b:	c3                   	ret
  50679c:	cc                   	int3
  50679d:	cc                   	int3
  50679e:	cc                   	int3
  50679f:	cc                   	int3
  5067a0:	56                   	push   esi
  5067a1:	8b f1                	mov    esi,ecx
  5067a3:	e8 d8 9e ff ff       	call   0x500680
  5067a8:	8b c6                	mov    eax,esi
  5067aa:	5e                   	pop    esi
  5067ab:	c3                   	ret
  5067ac:	cc                   	int3
  5067ad:	cc                   	int3
  5067ae:	cc                   	int3
  5067af:	cc                   	int3
  5067b0:	8b c1                	mov    eax,ecx
  5067b2:	c2 08 00             	ret    0x8
  5067b5:	cc                   	int3
  5067b6:	cc                   	int3
  5067b7:	cc                   	int3
  5067b8:	cc                   	int3
  5067b9:	cc                   	int3
  5067ba:	cc                   	int3
  5067bb:	cc                   	int3
  5067bc:	cc                   	int3
  5067bd:	cc                   	int3
  5067be:	cc                   	int3
  5067bf:	cc                   	int3
  5067c0:	56                   	push   esi
  5067c1:	8b f1                	mov    esi,ecx
  5067c3:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5067c6:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5067c9:	51                   	push   ecx
  5067ca:	8b ce                	mov    ecx,esi
  5067cc:	e8 4f e2 ff ff       	call   0x504a20
  5067d1:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5067d4:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  5067d7:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5067da:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  5067e1:	89 00                	mov    DWORD PTR [eax],eax
  5067e3:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  5067e6:	89 76 08             	mov    DWORD PTR [esi+0x8],esi
  5067e9:	5e                   	pop    esi
  5067ea:	c3                   	ret
  5067eb:	cc                   	int3
  5067ec:	cc                   	int3
  5067ed:	cc                   	int3
  5067ee:	cc                   	int3
  5067ef:	cc                   	int3
  5067f0:	8b c1                	mov    eax,ecx
  5067f2:	c2 08 00             	ret    0x8
  5067f5:	cc                   	int3
  5067f6:	cc                   	int3
  5067f7:	cc                   	int3
  5067f8:	cc                   	int3
  5067f9:	cc                   	int3
  5067fa:	cc                   	int3
  5067fb:	cc                   	int3
  5067fc:	cc                   	int3
  5067fd:	cc                   	int3
  5067fe:	cc                   	int3
  5067ff:	cc                   	int3
  506800:	56                   	push   esi
  506801:	8b 31                	mov    esi,DWORD PTR [ecx]
  506803:	e8 d8 9e ff ff       	call   0x5006e0
  506808:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  50680c:	89 30                	mov    DWORD PTR [eax],esi
  50680e:	5e                   	pop    esi
  50680f:	c2 08 00             	ret    0x8
  506812:	cc                   	int3
  506813:	cc                   	int3
  506814:	cc                   	int3
  506815:	cc                   	int3
  506816:	cc                   	int3
  506817:	cc                   	int3
  506818:	cc                   	int3
  506819:	cc                   	int3
  50681a:	cc                   	int3
  50681b:	cc                   	int3
  50681c:	cc                   	int3
  50681d:	cc                   	int3
  50681e:	cc                   	int3
  50681f:	cc                   	int3
  506820:	c3                   	ret
  506821:	cc                   	int3
  506822:	cc                   	int3
  506823:	cc                   	int3
  506824:	cc                   	int3
  506825:	cc                   	int3
  506826:	cc                   	int3
  506827:	cc                   	int3
  506828:	cc                   	int3
  506829:	cc                   	int3
  50682a:	cc                   	int3
  50682b:	cc                   	int3
  50682c:	cc                   	int3
  50682d:	cc                   	int3
  50682e:	cc                   	int3
  50682f:	cc                   	int3
  506830:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  506834:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  506838:	50                   	push   eax
  506839:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  50683d:	51                   	push   ecx
  50683e:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  506842:	51                   	push   ecx
  506843:	52                   	push   edx
  506844:	50                   	push   eax
  506845:	e8 c6 a0 ff ff       	call   0x500910
  50684a:	83 c4 14             	add    esp,0x14
  50684d:	c2 0c 00             	ret    0xc
  506850:	51                   	push   ecx
  506851:	8b 04 24             	mov    eax,DWORD PTR [esp]
  506854:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  506858:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  50685c:	50                   	push   eax
  50685d:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  506861:	51                   	push   ecx
  506862:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  506866:	52                   	push   edx
  506867:	50                   	push   eax
  506868:	51                   	push   ecx
  506869:	e8 b2 e2 ff ff       	call   0x504b20
  50686e:	83 c4 18             	add    esp,0x18
  506871:	c3                   	ret
  506872:	cc                   	int3
  506873:	cc                   	int3
  506874:	cc                   	int3
  506875:	cc                   	int3
  506876:	cc                   	int3
  506877:	cc                   	int3
  506878:	cc                   	int3
  506879:	cc                   	int3
  50687a:	cc                   	int3
  50687b:	cc                   	int3
  50687c:	cc                   	int3
  50687d:	cc                   	int3
  50687e:	cc                   	int3
  50687f:	cc                   	int3
  506880:	51                   	push   ecx
  506881:	8b 04 24             	mov    eax,DWORD PTR [esp]
  506884:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  506888:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  50688c:	50                   	push   eax
  50688d:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  506891:	51                   	push   ecx
  506892:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  506896:	52                   	push   edx
  506897:	50                   	push   eax
  506898:	51                   	push   ecx
  506899:	e8 d2 e2 ff ff       	call   0x504b70
  50689e:	83 c4 18             	add    esp,0x18
  5068a1:	c3                   	ret
  5068a2:	cc                   	int3
  5068a3:	cc                   	int3
  5068a4:	cc                   	int3
  5068a5:	cc                   	int3
  5068a6:	cc                   	int3
  5068a7:	cc                   	int3
  5068a8:	cc                   	int3
  5068a9:	cc                   	int3
  5068aa:	cc                   	int3
  5068ab:	cc                   	int3
  5068ac:	cc                   	int3
  5068ad:	cc                   	int3
  5068ae:	cc                   	int3
  5068af:	cc                   	int3
  5068b0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  5068b4:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  5068b8:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  5068bc:	2b ca                	sub    ecx,edx
  5068be:	8b 10                	mov    edx,DWORD PTR [eax]
  5068c0:	c1 f9 03             	sar    ecx,0x3
  5068c3:	03 d1                	add    edx,ecx
  5068c5:	89 10                	mov    DWORD PTR [eax],edx
  5068c7:	c3                   	ret
  5068c8:	cc                   	int3
  5068c9:	cc                   	int3
  5068ca:	cc                   	int3
  5068cb:	cc                   	int3
  5068cc:	cc                   	int3
  5068cd:	cc                   	int3
  5068ce:	cc                   	int3
  5068cf:	cc                   	int3
  5068d0:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5068d4:	8b c1                	mov    eax,ecx
  5068d6:	8d 48 18             	lea    ecx,[eax+0x18]
  5068d9:	89 09                	mov    DWORD PTR [ecx],ecx
  5068db:	89 49 04             	mov    DWORD PTR [ecx+0x4],ecx
  5068de:	33 c9                	xor    ecx,ecx
  5068e0:	89 48 20             	mov    DWORD PTR [eax+0x20],ecx
  5068e3:	89 48 2c             	mov    DWORD PTR [eax+0x2c],ecx
  5068e6:	89 48 30             	mov    DWORD PTR [eax+0x30],ecx
  5068e9:	89 48 34             	mov    DWORD PTR [eax+0x34],ecx
  5068ec:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  5068f0:	89 08                	mov    DWORD PTR [eax],ecx
  5068f2:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  5068f6:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  5068f9:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  5068fd:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  506900:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  506904:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  506907:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  50690b:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  50690e:	89 50 14             	mov    DWORD PTR [eax+0x14],edx
  506911:	c2 18 00             	ret    0x18
  506914:	cc                   	int3
  506915:	cc                   	int3
  506916:	cc                   	int3
  506917:	cc                   	int3
  506918:	cc                   	int3
  506919:	cc                   	int3
  50691a:	cc                   	int3
  50691b:	cc                   	int3
  50691c:	cc                   	int3
  50691d:	cc                   	int3
  50691e:	cc                   	int3
  50691f:	cc                   	int3
  506920:	83 c1 18             	add    ecx,0x18
  506923:	e9 18 fa ff ff       	jmp    0x506340
  506928:	cc                   	int3
  506929:	cc                   	int3
  50692a:	cc                   	int3
  50692b:	cc                   	int3
  50692c:	cc                   	int3
  50692d:	cc                   	int3
  50692e:	cc                   	int3
  50692f:	cc                   	int3
  506930:	51                   	push   ecx
  506931:	55                   	push   ebp
  506932:	56                   	push   esi
  506933:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  506937:	56                   	push   esi
  506938:	8b e9                	mov    ebp,ecx
  50693a:	e8 c1 a1 ff ff       	call   0x500b00
  50693f:	85 c0                	test   eax,eax
  506941:	74 0d                	je     0x506950
  506943:	8b 48 38             	mov    ecx,DWORD PTR [eax+0x38]
  506946:	41                   	inc    ecx
  506947:	5e                   	pop    esi
  506948:	89 48 38             	mov    DWORD PTR [eax+0x38],ecx
  50694b:	5d                   	pop    ebp
  50694c:	59                   	pop    ecx
  50694d:	c2 10 00             	ret    0x10
  506950:	6a 01                	push   0x1
  506952:	6a 01                	push   0x1
  506954:	56                   	push   esi
  506955:	e8 26 8d 15 00       	call   0x65f680
  50695a:	8b f0                	mov    esi,eax
  50695c:	83 c4 0c             	add    esp,0xc
  50695f:	85 f6                	test   esi,esi
  506961:	75 06                	jne    0x506969
  506963:	5e                   	pop    esi
  506964:	5d                   	pop    ebp
  506965:	59                   	pop    ecx
  506966:	c2 10 00             	ret    0x10
  506969:	57                   	push   edi
  50696a:	56                   	push   esi
  50696b:	e8 80 6f 14 00       	call   0x64d8f0
  506970:	8b f8                	mov    edi,eax
  506972:	56                   	push   esi
  506973:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  506977:	e8 54 45 15 00       	call   0x65aed0
  50697c:	83 c4 08             	add    esp,0x8
  50697f:	83 ff 40             	cmp    edi,0x40
  506982:	7f 09                	jg     0x50698d
  506984:	5f                   	pop    edi
  506985:	5e                   	pop    esi
  506986:	33 c0                	xor    eax,eax
  506988:	5d                   	pop    ebp
  506989:	59                   	pop    ecx
  50698a:	c2 10 00             	ret    0x10
  50698d:	53                   	push   ebx
  50698e:	6a 40                	push   0x40
  506990:	6a 10                	push   0x10
  506992:	e8 d9 f0 f5 ff       	call   0x465a70
  506997:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  50699b:	8b d8                	mov    ebx,eax
  50699d:	33 c0                	xor    eax,eax
  50699f:	8b cb                	mov    ecx,ebx
  5069a1:	89 01                	mov    DWORD PTR [ecx],eax
  5069a3:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5069a6:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  5069a9:	89 41 0c             	mov    DWORD PTR [ecx+0xc],eax
  5069ac:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  5069b0:	89 53 08             	mov    DWORD PTR [ebx+0x8],edx
  5069b3:	89 43 0c             	mov    DWORD PTR [ebx+0xc],eax
  5069b6:	8b 0d b0 5f 91 00    	mov    ecx,DWORD PTR ds:0x915fb0
  5069bc:	51                   	push   ecx
  5069bd:	e8 7e f9 f5 ff       	call   0x466340
  5069c2:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  5069c6:	8b f0                	mov    esi,eax
  5069c8:	33 c0                	xor    eax,eax
  5069ca:	b9 11 00 00 00       	mov    ecx,0x11
  5069cf:	8b fe                	mov    edi,esi
  5069d1:	52                   	push   edx
  5069d2:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  5069d4:	e8 97 af f5 ff       	call   0x461970
  5069d9:	8b 7c 24 20          	mov    edi,DWORD PTR [esp+0x20]
  5069dd:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  5069e0:	66 8b 44 24 34       	mov    ax,WORD PTR [esp+0x34]
  5069e5:	66 89 46 0c          	mov    WORD PTR [esi+0xc],ax
  5069e9:	c7 46 18 00 00 00 00 	mov    DWORD PTR [esi+0x18],0x0
  5069f0:	c7 46 38 01 00 00 00 	mov    DWORD PTR [esi+0x38],0x1
  5069f7:	89 5e 10             	mov    DWORD PTR [esi+0x10],ebx
  5069fa:	8b 4d 1c             	mov    ecx,DWORD PTR [ebp+0x1c]
  5069fd:	8d 45 18             	lea    eax,[ebp+0x18]
  506a00:	89 31                	mov    DWORD PTR [ecx],esi
  506a02:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  506a05:	89 4e 04             	mov    DWORD PTR [esi+0x4],ecx
  506a08:	89 06                	mov    DWORD PTR [esi],eax
  506a0a:	8b 4d 2c             	mov    ecx,DWORD PTR [ebp+0x2c]
  506a0d:	83 c4 10             	add    esp,0x10
  506a10:	41                   	inc    ecx
  506a11:	81 ff 00 80 00 00    	cmp    edi,0x8000
  506a17:	89 4d 2c             	mov    DWORD PTR [ebp+0x2c],ecx
  506a1a:	7c 05                	jl     0x506a21
  506a1c:	bf 00 80 00 00       	mov    edi,0x8000
  506a21:	68 40 20 00 00       	push   0x2040
  506a26:	57                   	push   edi
  506a27:	e8 44 f0 f5 ff       	call   0x465a70
  506a2c:	6a 00                	push   0x0
  506a2e:	56                   	push   esi
  506a2f:	55                   	push   ebp
  506a30:	68 80 4d 50 00       	push   0x504d80
  506a35:	89 46 1c             	mov    DWORD PTR [esi+0x1c],eax
  506a38:	57                   	push   edi
  506a39:	89 3b                	mov    DWORD PTR [ebx],edi
  506a3b:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  506a3e:	8b 56 1c             	mov    edx,DWORD PTR [esi+0x1c]
  506a41:	6a 00                	push   0x0
  506a43:	51                   	push   ecx
  506a44:	52                   	push   edx
  506a45:	e8 c6 a5 15 00       	call   0x661010
  506a4a:	83 c4 28             	add    esp,0x28
  506a4d:	5b                   	pop    ebx
  506a4e:	5f                   	pop    edi
  506a4f:	8b c6                	mov    eax,esi
  506a51:	5e                   	pop    esi
  506a52:	5d                   	pop    ebp
  506a53:	59                   	pop    ecx
  506a54:	c2 10 00             	ret    0x10
  506a57:	cc                   	int3
  506a58:	cc                   	int3
  506a59:	cc                   	int3
  506a5a:	cc                   	int3
  506a5b:	cc                   	int3
  506a5c:	cc                   	int3
  506a5d:	cc                   	int3
  506a5e:	cc                   	int3
  506a5f:	cc                   	int3
  506a60:	53                   	push   ebx
  506a61:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  506a65:	56                   	push   esi
  506a66:	57                   	push   edi
  506a67:	53                   	push   ebx
  506a68:	8b f9                	mov    edi,ecx
  506a6a:	e8 91 a0 ff ff       	call   0x500b00
  506a6f:	8b f0                	mov    esi,eax
  506a71:	85 f6                	test   esi,esi
  506a73:	75 06                	jne    0x506a7b
  506a75:	5f                   	pop    edi
  506a76:	5e                   	pop    esi
  506a77:	5b                   	pop    ebx
  506a78:	c2 04 00             	ret    0x4
  506a7b:	ff 4e 38             	dec    DWORD PTR [esi+0x38]
  506a7e:	75 5d                	jne    0x506add
  506a80:	53                   	push   ebx
  506a81:	8b cf                	mov    ecx,edi
  506a83:	c6 46 0e 00          	mov    BYTE PTR [esi+0xe],0x0
  506a87:	e8 c4 a5 ff ff       	call   0x501050
  506a8c:	56                   	push   esi
  506a8d:	ff 57 14             	call   DWORD PTR [edi+0x14]
  506a90:	8b 06                	mov    eax,DWORD PTR [esi]
  506a92:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  506a95:	89 01                	mov    DWORD PTR [ecx],eax
  506a97:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  506a9a:	8b 46 1c             	mov    eax,DWORD PTR [esi+0x1c]
  506a9d:	83 c4 04             	add    esp,0x4
  506aa0:	85 c0                	test   eax,eax
  506aa2:	74 09                	je     0x506aad
  506aa4:	50                   	push   eax
  506aa5:	e8 46 eb f5 ff       	call   0x4655f0
  506aaa:	83 c4 04             	add    esp,0x4
  506aad:	8b 46 20             	mov    eax,DWORD PTR [esi+0x20]
  506ab0:	85 c0                	test   eax,eax
  506ab2:	74 09                	je     0x506abd
  506ab4:	50                   	push   eax
  506ab5:	e8 46 d4 15 00       	call   0x663f00
  506aba:	83 c4 04             	add    esp,0x4
  506abd:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  506ac0:	50                   	push   eax
  506ac1:	e8 ba ae f5 ff       	call   0x461980
  506ac6:	8b 0d b0 5f 91 00    	mov    ecx,DWORD PTR ds:0x915fb0
  506acc:	56                   	push   esi
  506acd:	51                   	push   ecx
  506ace:	e8 cd d1 f5 ff       	call   0x463ca0
  506ad3:	8b 47 2c             	mov    eax,DWORD PTR [edi+0x2c]
  506ad6:	83 c4 0c             	add    esp,0xc
  506ad9:	48                   	dec    eax
  506ada:	89 47 2c             	mov    DWORD PTR [edi+0x2c],eax
  506add:	5f                   	pop    edi
  506ade:	5e                   	pop    esi
  506adf:	b8 01 00 00 00       	mov    eax,0x1
  506ae4:	5b                   	pop    ebx
  506ae5:	c2 04 00             	ret    0x4
  506ae8:	cc                   	int3
  506ae9:	cc                   	int3
  506aea:	cc                   	int3
  506aeb:	cc                   	int3
  506aec:	cc                   	int3
  506aed:	cc                   	int3
  506aee:	cc                   	int3
  506aef:	cc                   	int3
  506af0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  506af4:	56                   	push   esi
  506af5:	8b f1                	mov    esi,ecx
  506af7:	33 c9                	xor    ecx,ecx
  506af9:	3b c1                	cmp    eax,ecx
  506afb:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  506afe:	89 4e 10             	mov    DWORD PTR [esi+0x10],ecx
  506b01:	89 4e 14             	mov    DWORD PTR [esi+0x14],ecx
  506b04:	74 16                	je     0x506b1c
  506b06:	a1 04 74 91 00       	mov    eax,ds:0x917404
  506b0b:	89 30                	mov    DWORD PTR [eax],esi
  506b0d:	89 35 04 74 91 00    	mov    DWORD PTR ds:0x917404,esi
  506b13:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  506b16:	c7 06 00 74 91 00    	mov    DWORD PTR [esi],0x917400
  506b1c:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  506b1f:	3b c1                	cmp    eax,ecx
  506b21:	74 12                	je     0x506b35
  506b23:	51                   	push   ecx
  506b24:	50                   	push   eax
  506b25:	e8 c6 ad ff ff       	call   0x5018f0
  506b2a:	83 c4 08             	add    esp,0x8
  506b2d:	50                   	push   eax
  506b2e:	8b ce                	mov    ecx,esi
  506b30:	e8 8b a9 ff ff       	call   0x5014c0
  506b35:	5e                   	pop    esi
  506b36:	c2 04 00             	ret    0x4
  506b39:	cc                   	int3
  506b3a:	cc                   	int3
  506b3b:	cc                   	int3
  506b3c:	cc                   	int3
  506b3d:	cc                   	int3
  506b3e:	cc                   	int3
  506b3f:	cc                   	int3
  506b40:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  506b43:	85 c9                	test   ecx,ecx
  506b45:	74 05                	je     0x506b4c
  506b47:	e9 44 e6 ff ff       	jmp    0x505190
  506b4c:	c2 08 00             	ret    0x8
  506b4f:	cc                   	int3
  506b50:	a1 60 58 92 00       	mov    eax,ds:0x925860
  506b55:	85 c0                	test   eax,eax
  506b57:	56                   	push   esi
  506b58:	57                   	push   edi
  506b59:	74 4c                	je     0x506ba7
  506b5b:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  506b5f:	8b 87 88 00 00 00    	mov    eax,DWORD PTR [edi+0x88]
  506b65:	8d 8f 88 00 00 00    	lea    ecx,[edi+0x88]
  506b6b:	3b c1                	cmp    eax,ecx
  506b6d:	0f 84 11 01 00 00    	je     0x506c84
  506b73:	8b 01                	mov    eax,DWORD PTR [ecx]
  506b75:	8b 10                	mov    edx,DWORD PTR [eax]
  506b77:	8b 70 04             	mov    esi,DWORD PTR [eax+0x4]
  506b7a:	89 16                	mov    DWORD PTR [esi],edx
  506b7c:	89 72 04             	mov    DWORD PTR [edx+0x4],esi
  506b7f:	8b 15 d4 75 91 00    	mov    edx,DWORD PTR ds:0x9175d4
  506b85:	89 02                	mov    DWORD PTR [edx],eax
  506b87:	a3 d4 75 91 00       	mov    ds:0x9175d4,eax
  506b8c:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  506b8f:	c7 00 d0 75 91 00    	mov    DWORD PTR [eax],0x9175d0
  506b95:	8b 15 60 58 92 00    	mov    edx,DWORD PTR ds:0x925860
  506b9b:	03 d7                	add    edx,edi
  506b9d:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  506ba0:	39 09                	cmp    DWORD PTR [ecx],ecx
  506ba2:	75 cf                	jne    0x506b73
  506ba4:	5f                   	pop    edi
  506ba5:	5e                   	pop    esi
  506ba6:	c3                   	ret
  506ba7:	53                   	push   ebx
  506ba8:	e8 93 62 f5 ff       	call   0x45ce40
  506bad:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  506bb1:	8d b9 88 00 00 00    	lea    edi,[ecx+0x88]
  506bb7:	8b d8                	mov    ebx,eax
  506bb9:	39 3f                	cmp    DWORD PTR [edi],edi
  506bbb:	74 6b                	je     0x506c28
  506bbd:	33 c0                	xor    eax,eax
  506bbf:	f6 41 0f 01          	test   BYTE PTR [ecx+0xf],0x1
  506bc3:	74 0d                	je     0x506bd2
  506bc5:	8b 49 10             	mov    ecx,DWORD PTR [ecx+0x10]
  506bc8:	50                   	push   eax
  506bc9:	51                   	push   ecx
  506bca:	e8 21 ad ff ff       	call   0x5018f0
  506bcf:	83 c4 08             	add    esp,0x8
  506bd2:	39 3f                	cmp    DWORD PTR [edi],edi
  506bd4:	74 52                	je     0x506c28
  506bd6:	8b 0f                	mov    ecx,DWORD PTR [edi]
  506bd8:	8b 51 08             	mov    edx,DWORD PTR [ecx+0x8]
  506bdb:	85 d2                	test   edx,edx
  506bdd:	74 45                	je     0x506c24
  506bdf:	3b 41 0c             	cmp    eax,DWORD PTR [ecx+0xc]
  506be2:	74 40                	je     0x506c24
  506be4:	85 c0                	test   eax,eax
  506be6:	8b 11                	mov    edx,DWORD PTR [ecx]
  506be8:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  506beb:	89 16                	mov    DWORD PTR [esi],edx
  506bed:	89 72 04             	mov    DWORD PTR [edx+0x4],esi
  506bf0:	74 18                	je     0x506c0a
  506bf2:	8b b0 8c 00 00 00    	mov    esi,DWORD PTR [eax+0x8c]
  506bf8:	8d 90 88 00 00 00    	lea    edx,[eax+0x88]
  506bfe:	89 0e                	mov    DWORD PTR [esi],ecx
  506c00:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  506c03:	89 71 04             	mov    DWORD PTR [ecx+0x4],esi
  506c06:	89 11                	mov    DWORD PTR [ecx],edx
  506c08:	eb 17                	jmp    0x506c21
  506c0a:	8b 15 04 74 91 00    	mov    edx,DWORD PTR ds:0x917404
  506c10:	89 0a                	mov    DWORD PTR [edx],ecx
  506c12:	89 0d 04 74 91 00    	mov    DWORD PTR ds:0x917404,ecx
  506c18:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  506c1b:	c7 01 00 74 91 00    	mov    DWORD PTR [ecx],0x917400
  506c21:	89 41 0c             	mov    DWORD PTR [ecx+0xc],eax
  506c24:	39 3f                	cmp    DWORD PTR [edi],edi
  506c26:	75 ae                	jne    0x506bd6
  506c28:	e8 13 62 f5 ff       	call   0x45ce40
  506c2d:	50                   	push   eax
  506c2e:	53                   	push   ebx
  506c2f:	e8 3c 62 f5 ff       	call   0x45ce70
  506c34:	d9 05 c0 5f 91 00    	fld    DWORD PTR ds:0x915fc0
  506c3a:	d8 d9                	fcomp  st(1)
  506c3c:	83 c4 08             	add    esp,0x8
  506c3f:	5b                   	pop    ebx
  506c40:	df e0                	fnstsw ax
  506c42:	f6 c4 41             	test   ah,0x41
  506c45:	75 08                	jne    0x506c4f
  506c47:	d9 05 c0 5f 91 00    	fld    DWORD PTR ds:0x915fc0
  506c4d:	eb 02                	jmp    0x506c51
  506c4f:	d9 c0                	fld    st(0)
  506c51:	a1 d4 5f 91 00       	mov    eax,ds:0x915fd4
  506c56:	d9 1d c0 5f 91 00    	fstp   DWORD PTR ds:0x915fc0
  506c5c:	d9 05 c8 5f 91 00    	fld    DWORD PTR ds:0x915fc8
  506c62:	40                   	inc    eax
  506c63:	d8 c1                	fadd   st,st(1)
  506c65:	a3 d4 5f 91 00       	mov    ds:0x915fd4,eax
  506c6a:	d9 1d c8 5f 91 00    	fstp   DWORD PTR ds:0x915fc8
  506c70:	dd d8                	fstp   st(0)
  506c72:	d9 05 c4 5f 91 00    	fld    DWORD PTR ds:0x915fc4
  506c78:	d8 05 c8 5f 91 00    	fadd   DWORD PTR ds:0x915fc8
  506c7e:	d9 1d cc 5f 91 00    	fstp   DWORD PTR ds:0x915fcc
  506c84:	5f                   	pop    edi
  506c85:	5e                   	pop    esi
  506c86:	c3                   	ret
  506c87:	cc                   	int3
  506c88:	cc                   	int3
  506c89:	cc                   	int3
  506c8a:	cc                   	int3
  506c8b:	cc                   	int3
  506c8c:	cc                   	int3
  506c8d:	cc                   	int3
  506c8e:	cc                   	int3
  506c8f:	cc                   	int3
  506c90:	56                   	push   esi
  506c91:	57                   	push   edi
  506c92:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  506c96:	8b 87 80 00 00 00    	mov    eax,DWORD PTR [edi+0x80]
  506c9c:	8d b7 80 00 00 00    	lea    esi,[edi+0x80]
  506ca2:	3b c6                	cmp    eax,esi
  506ca4:	74 1b                	je     0x506cc1
  506ca6:	8b 06                	mov    eax,DWORD PTR [esi]
  506ca8:	8b 08                	mov    ecx,DWORD PTR [eax]
  506caa:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506cad:	89 0a                	mov    DWORD PTR [edx],ecx
  506caf:	50                   	push   eax
  506cb0:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  506cb3:	e8 88 f7 f5 ff       	call   0x466440
  506cb8:	8b 06                	mov    eax,DWORD PTR [esi]
  506cba:	83 c4 04             	add    esp,0x4
  506cbd:	3b c6                	cmp    eax,esi
  506cbf:	75 e5                	jne    0x506ca6
  506cc1:	8b 87 88 00 00 00    	mov    eax,DWORD PTR [edi+0x88]
  506cc7:	8d b7 88 00 00 00    	lea    esi,[edi+0x88]
  506ccd:	3b c6                	cmp    eax,esi
  506ccf:	74 1b                	je     0x506cec
  506cd1:	8b 06                	mov    eax,DWORD PTR [esi]
  506cd3:	8b 08                	mov    ecx,DWORD PTR [eax]
  506cd5:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  506cd8:	89 0a                	mov    DWORD PTR [edx],ecx
  506cda:	50                   	push   eax
  506cdb:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  506cde:	e8 5d f7 f5 ff       	call   0x466440
  506ce3:	8b 06                	mov    eax,DWORD PTR [esi]
  506ce5:	83 c4 04             	add    esp,0x4
  506ce8:	3b c6                	cmp    eax,esi
  506cea:	75 e5                	jne    0x506cd1
  506cec:	33 c0                	xor    eax,eax
  506cee:	66 89 47 7c          	mov    WORD PTR [edi+0x7c],ax
  506cf2:	66 89 47 7e          	mov    WORD PTR [edi+0x7e],ax
  506cf6:	5f                   	pop    edi
  506cf7:	5e                   	pop    esi
  506cf8:	c3                   	ret
  506cf9:	cc                   	int3
  506cfa:	cc                   	int3
  506cfb:	cc                   	int3
  506cfc:	cc                   	int3
  506cfd:	cc                   	int3
  506cfe:	cc                   	int3
  506cff:	cc                   	int3
  506d00:	51                   	push   ecx
  506d01:	56                   	push   esi
  506d02:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  506d06:	56                   	push   esi
  506d07:	e8 84 ff ff ff       	call   0x506c90
  506d0c:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  506d0f:	33 c9                	xor    ecx,ecx
  506d11:	83 c4 04             	add    esp,0x4
  506d14:	85 c0                	test   eax,eax
  506d16:	89 4c 24 04          	mov    DWORD PTR [esp+0x4],ecx
  506d1a:	0f 8e b5 00 00 00    	jle    0x506dd5
  506d20:	53                   	push   ebx
  506d21:	55                   	push   ebp
  506d22:	57                   	push   edi
  506d23:	8b 46 74             	mov    eax,DWORD PTR [esi+0x74]
  506d26:	8b 5c c8 04          	mov    ebx,DWORD PTR [eax+ecx*8+0x4]
  506d2a:	85 db                	test   ebx,ebx
  506d2c:	0f 84 90 00 00 00    	je     0x506dc2
  506d32:	8a 53 19             	mov    dl,BYTE PTR [ebx+0x19]
  506d35:	33 c0                	xor    eax,eax
  506d37:	84 d2                	test   dl,dl
  506d39:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  506d3d:	0f 8e 7f 00 00 00    	jle    0x506dc2
  506d43:	8b 4b 2c             	mov    ecx,DWORD PTR [ebx+0x2c]
  506d46:	8b 54 c1 04          	mov    edx,DWORD PTR [ecx+eax*8+0x4]
  506d4a:	8d 3c c1             	lea    edi,[ecx+eax*8]
  506d4d:	3b 15 40 60 91 00    	cmp    edx,DWORD PTR ds:0x916040
  506d53:	75 2d                	jne    0x506d82
  506d55:	8b 86 88 00 00 00    	mov    eax,DWORD PTR [esi+0x88]
  506d5b:	8d 8e 88 00 00 00    	lea    ecx,[esi+0x88]
  506d61:	3b c1                	cmp    eax,ecx
  506d63:	74 11                	je     0x506d76
  506d65:	8b 52 24             	mov    edx,DWORD PTR [edx+0x24]
  506d68:	8b 68 08             	mov    ebp,DWORD PTR [eax+0x8]
  506d6b:	39 55 00             	cmp    DWORD PTR [ebp+0x0],edx
  506d6e:	74 3d                	je     0x506dad
  506d70:	8b 00                	mov    eax,DWORD PTR [eax]
  506d72:	3b c1                	cmp    eax,ecx
  506d74:	75 f2                	jne    0x506d68
  506d76:	57                   	push   edi
  506d77:	e8 44 d6 ff ff       	call   0x5043c0
  506d7c:	66 ff 46 7e          	inc    WORD PTR [esi+0x7e]
  506d80:	eb 2b                	jmp    0x506dad
  506d82:	8b 86 80 00 00 00    	mov    eax,DWORD PTR [esi+0x80]
  506d88:	8d 8e 80 00 00 00    	lea    ecx,[esi+0x80]
  506d8e:	3b c1                	cmp    eax,ecx
  506d90:	74 0e                	je     0x506da0
  506d92:	8b 7a 68             	mov    edi,DWORD PTR [edx+0x68]
  506d95:	3b 78 08             	cmp    edi,DWORD PTR [eax+0x8]
  506d98:	74 13                	je     0x506dad
  506d9a:	8b 00                	mov    eax,DWORD PTR [eax]
  506d9c:	3b c1                	cmp    eax,ecx
  506d9e:	75 f5                	jne    0x506d95
  506da0:	8b 52 68             	mov    edx,DWORD PTR [edx+0x68]
  506da3:	52                   	push   edx
  506da4:	e8 d7 d5 ff ff       	call   0x504380
  506da9:	66 ff 46 7c          	inc    WORD PTR [esi+0x7c]
  506dad:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  506db1:	0f be 4b 19          	movsx  ecx,BYTE PTR [ebx+0x19]
  506db5:	40                   	inc    eax
  506db6:	3b c1                	cmp    eax,ecx
  506db8:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  506dbc:	7c 85                	jl     0x506d43
  506dbe:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  506dc2:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  506dc5:	41                   	inc    ecx
  506dc6:	3b c8                	cmp    ecx,eax
  506dc8:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  506dcc:	0f 8c 51 ff ff ff    	jl     0x506d23
  506dd2:	5f                   	pop    edi
  506dd3:	5d                   	pop    ebp
  506dd4:	5b                   	pop    ebx
  506dd5:	5e                   	pop    esi
  506dd6:	59                   	pop    ecx
  506dd7:	c3                   	ret
  506dd8:	cc                   	int3
  506dd9:	cc                   	int3
  506dda:	cc                   	int3
  506ddb:	cc                   	int3
  506ddc:	cc                   	int3
  506ddd:	cc                   	int3
  506dde:	cc                   	int3
  506ddf:	cc                   	int3
  506de0:	51                   	push   ecx
  506de1:	53                   	push   ebx
  506de2:	8b 1d d0 a0 91 00    	mov    ebx,DWORD PTR ds:0x91a0d0
  506de8:	81 fb d0 a0 91 00    	cmp    ebx,0x91a0d0
  506dee:	0f 84 f7 00 00 00    	je     0x506eeb
  506df4:	55                   	push   ebp
  506df5:	56                   	push   esi
  506df6:	57                   	push   edi
  506df7:	8b 7c 24 1c          	mov    edi,DWORD PTR [esp+0x1c]
  506dfb:	eb 03                	jmp    0x506e00
  506dfd:	8d 49 00             	lea    ecx,[ecx+0x0]
  506e00:	66 83 7b 7c ff       	cmp    WORD PTR [ebx+0x7c],0xffff
  506e05:	75 09                	jne    0x506e10
  506e07:	53                   	push   ebx
  506e08:	e8 f3 fe ff ff       	call   0x506d00
  506e0d:	83 c4 04             	add    esp,0x4
  506e10:	8b 83 80 00 00 00    	mov    eax,DWORD PTR [ebx+0x80]
  506e16:	8d 8b 80 00 00 00    	lea    ecx,[ebx+0x80]
  506e1c:	3b c1                	cmp    eax,ecx
  506e1e:	0f 84 b6 00 00 00    	je     0x506eda
  506e24:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  506e28:	3b 50 08             	cmp    edx,DWORD PTR [eax+0x8]
  506e2b:	74 0b                	je     0x506e38
  506e2d:	8b 00                	mov    eax,DWORD PTR [eax]
  506e2f:	3b c1                	cmp    eax,ecx
  506e31:	75 f1                	jne    0x506e24
  506e33:	e9 a2 00 00 00       	jmp    0x506eda
  506e38:	8b 43 0c             	mov    eax,DWORD PTR [ebx+0xc]
  506e3b:	33 ed                	xor    ebp,ebp
  506e3d:	85 c0                	test   eax,eax
  506e3f:	89 6c 24 10          	mov    DWORD PTR [esp+0x10],ebp
  506e43:	0f 8e 91 00 00 00    	jle    0x506eda
  506e49:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506e50:	8b 43 74             	mov    eax,DWORD PTR [ebx+0x74]
  506e53:	8b 44 e8 04          	mov    eax,DWORD PTR [eax+ebp*8+0x4]
  506e57:	85 c0                	test   eax,eax
  506e59:	74 6f                	je     0x506eca
  506e5b:	85 ff                	test   edi,edi
  506e5d:	8a 48 19             	mov    cl,BYTE PTR [eax+0x19]
  506e60:	74 32                	je     0x506e94
  506e62:	33 d2                	xor    edx,edx
  506e64:	84 c9                	test   cl,cl
  506e66:	7e 62                	jle    0x506eca
  506e68:	eb 06                	jmp    0x506e70
  506e6a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  506e70:	8b 48 2c             	mov    ecx,DWORD PTR [eax+0x2c]
  506e73:	8b 74 d1 04          	mov    esi,DWORD PTR [ecx+edx*8+0x4]
  506e77:	3b f7                	cmp    esi,edi
  506e79:	8d 0c d1             	lea    ecx,[ecx+edx*8]
  506e7c:	75 0b                	jne    0x506e89
  506e7e:	8b 35 60 58 92 00    	mov    esi,DWORD PTR ds:0x925860
  506e84:	03 f7                	add    esi,edi
  506e86:	89 71 04             	mov    DWORD PTR [ecx+0x4],esi
  506e89:	0f be 48 19          	movsx  ecx,BYTE PTR [eax+0x19]
  506e8d:	42                   	inc    edx
  506e8e:	3b d1                	cmp    edx,ecx
  506e90:	7c de                	jl     0x506e70
  506e92:	eb 36                	jmp    0x506eca
  506e94:	33 f6                	xor    esi,esi
  506e96:	84 c9                	test   cl,cl
  506e98:	7e 30                	jle    0x506eca
  506e9a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  506ea0:	8b 50 2c             	mov    edx,DWORD PTR [eax+0x2c]
  506ea3:	8b 6c 24 18          	mov    ebp,DWORD PTR [esp+0x18]
  506ea7:	8d 0c f2             	lea    ecx,[edx+esi*8]
  506eaa:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  506ead:	39 6a 68             	cmp    DWORD PTR [edx+0x68],ebp
  506eb0:	75 0b                	jne    0x506ebd
  506eb2:	8b 2d 60 58 92 00    	mov    ebp,DWORD PTR ds:0x925860
  506eb8:	03 ea                	add    ebp,edx
  506eba:	89 69 04             	mov    DWORD PTR [ecx+0x4],ebp
  506ebd:	0f be 48 19          	movsx  ecx,BYTE PTR [eax+0x19]
  506ec1:	46                   	inc    esi
  506ec2:	3b f1                	cmp    esi,ecx
  506ec4:	7c da                	jl     0x506ea0
  506ec6:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  506eca:	8b 43 0c             	mov    eax,DWORD PTR [ebx+0xc]
  506ecd:	45                   	inc    ebp
  506ece:	3b e8                	cmp    ebp,eax
  506ed0:	89 6c 24 10          	mov    DWORD PTR [esp+0x10],ebp
  506ed4:	0f 8c 76 ff ff ff    	jl     0x506e50
  506eda:	8b 1b                	mov    ebx,DWORD PTR [ebx]
  506edc:	81 fb d0 a0 91 00    	cmp    ebx,0x91a0d0
  506ee2:	0f 85 18 ff ff ff    	jne    0x506e00
  506ee8:	5f                   	pop    edi
  506ee9:	5e                   	pop    esi
  506eea:	5d                   	pop    ebp
  506eeb:	5b                   	pop    ebx
  506eec:	59                   	pop    ecx
  506eed:	c3                   	ret
  506eee:	cc                   	int3
  506eef:	cc                   	int3
  506ef0:	51                   	push   ecx
  506ef1:	8a 44 24 10          	mov    al,BYTE PTR [esp+0x10]
  506ef5:	53                   	push   ebx
  506ef6:	55                   	push   ebp
  506ef7:	56                   	push   esi
  506ef8:	84 c0                	test   al,al
  506efa:	a1 60 58 92 00       	mov    eax,ds:0x925860
  506eff:	57                   	push   edi
  506f00:	0f 84 27 01 00 00    	je     0x50702d
  506f06:	85 c0                	test   eax,eax
  506f08:	0f 85 c8 01 00 00    	jne    0x5070d6
  506f0e:	8b 3d d0 a0 91 00    	mov    edi,DWORD PTR ds:0x91a0d0
  506f14:	81 ff d0 a0 91 00    	cmp    edi,0x91a0d0
  506f1a:	0f 84 b6 01 00 00    	je     0x5070d6
  506f20:	66 83 7f 7c ff       	cmp    WORD PTR [edi+0x7c],0xffff
  506f25:	75 09                	jne    0x506f30
  506f27:	57                   	push   edi
  506f28:	e8 d3 fd ff ff       	call   0x506d00
  506f2d:	83 c4 04             	add    esp,0x4
  506f30:	8b b7 88 00 00 00    	mov    esi,DWORD PTR [edi+0x88]
  506f36:	8d 87 88 00 00 00    	lea    eax,[edi+0x88]
  506f3c:	3b f0                	cmp    esi,eax
  506f3e:	c6 44 24 20 00       	mov    BYTE PTR [esp+0x20],0x0
  506f43:	0f 84 d0 00 00 00    	je     0x507019
  506f49:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  506f50:	8b 06                	mov    eax,DWORD PTR [esi]
  506f52:	8b 5e 08             	mov    ebx,DWORD PTR [esi+0x8]
  506f55:	8b 6b 04             	mov    ebp,DWORD PTR [ebx+0x4]
  506f58:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  506f5c:	3b 2d 40 60 91 00    	cmp    ebp,DWORD PTR ds:0x916040
  506f62:	75 22                	jne    0x506f86
  506f64:	3b 2d 40 60 91 00    	cmp    ebp,DWORD PTR ds:0x916040
  506f6a:	75 16                	jne    0x506f82
  506f6c:	8b 0b                	mov    ecx,DWORD PTR [ebx]
  506f6e:	51                   	push   ecx
  506f6f:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  506f73:	e8 08 bf ff ff       	call   0x502e80
  506f78:	85 c0                	test   eax,eax
  506f7a:	74 06                	je     0x506f82
  506f7c:	c6 40 53 01          	mov    BYTE PTR [eax+0x53],0x1
  506f80:	eb 02                	jmp    0x506f84
  506f82:	8b c5                	mov    eax,ebp
  506f84:	8b e8                	mov    ebp,eax
  506f86:	3b 6b 04             	cmp    ebp,DWORD PTR [ebx+0x4]
  506f89:	74 1c                	je     0x506fa7
  506f8b:	8b 06                	mov    eax,DWORD PTR [esi]
  506f8d:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  506f90:	89 01                	mov    DWORD PTR [ecx],eax
  506f92:	56                   	push   esi
  506f93:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  506f96:	e8 a5 f4 f5 ff       	call   0x466440
  506f9b:	83 c4 04             	add    esp,0x4
  506f9e:	66 ff 4f 7e          	dec    WORD PTR [edi+0x7e]
  506fa2:	c6 44 24 20 01       	mov    BYTE PTR [esp+0x20],0x1
  506fa7:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  506fab:	8d 87 88 00 00 00    	lea    eax,[edi+0x88]
  506fb1:	3b f0                	cmp    esi,eax
  506fb3:	75 9b                	jne    0x506f50
  506fb5:	8a 44 24 20          	mov    al,BYTE PTR [esp+0x20]
  506fb9:	84 c0                	test   al,al
  506fbb:	74 5c                	je     0x507019
  506fbd:	8b 87 80 00 00 00    	mov    eax,DWORD PTR [edi+0x80]
  506fc3:	8d 8f 80 00 00 00    	lea    ecx,[edi+0x80]
  506fc9:	3b c1                	cmp    eax,ecx
  506fcb:	74 14                	je     0x506fe1
  506fcd:	8d 49 00             	lea    ecx,[ecx+0x0]
  506fd0:	8b 5c 24 18          	mov    ebx,DWORD PTR [esp+0x18]
  506fd4:	3b 58 08             	cmp    ebx,DWORD PTR [eax+0x8]
  506fd7:	74 16                	je     0x506fef
  506fd9:	8b 00                	mov    eax,DWORD PTR [eax]
  506fdb:	3b c1                	cmp    eax,ecx
  506fdd:	75 f1                	jne    0x506fd0
  506fdf:	eb 04                	jmp    0x506fe5
  506fe1:	8b 5c 24 18          	mov    ebx,DWORD PTR [esp+0x18]
  506fe5:	53                   	push   ebx
  506fe6:	e8 95 d3 ff ff       	call   0x504380
  506feb:	66 ff 47 7c          	inc    WORD PTR [edi+0x7c]
  506fef:	8b 47 0c             	mov    eax,DWORD PTR [edi+0xc]
  506ff2:	33 f6                	xor    esi,esi
  506ff4:	85 c0                	test   eax,eax
  506ff6:	7e 21                	jle    0x507019
  506ff8:	eb 06                	jmp    0x507000
  506ffa:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  507000:	8b 57 74             	mov    edx,DWORD PTR [edi+0x74]
  507003:	8b 4c f2 04          	mov    ecx,DWORD PTR [edx+esi*8+0x4]
  507007:	85 c9                	test   ecx,ecx
  507009:	74 06                	je     0x507011
  50700b:	53                   	push   ebx
  50700c:	e8 2f e2 ff ff       	call   0x505240
  507011:	8b 47 0c             	mov    eax,DWORD PTR [edi+0xc]
  507014:	46                   	inc    esi
  507015:	3b f0                	cmp    esi,eax
  507017:	7c e7                	jl     0x507000
  507019:	8b 3f                	mov    edi,DWORD PTR [edi]
  50701b:	81 ff d0 a0 91 00    	cmp    edi,0x91a0d0
  507021:	0f 85 f9 fe ff ff    	jne    0x506f20
  507027:	5f                   	pop    edi
  507028:	5e                   	pop    esi
  507029:	5d                   	pop    ebp
  50702a:	5b                   	pop    ebx
  50702b:	59                   	pop    ecx
  50702c:	c3                   	ret
  50702d:	85 c0                	test   eax,eax
  50702f:	74 18                	je     0x507049
  507031:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  507035:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  507039:	50                   	push   eax
  50703a:	51                   	push   ecx
  50703b:	e8 a0 fd ff ff       	call   0x506de0
  507040:	83 c4 08             	add    esp,0x8
  507043:	5f                   	pop    edi
  507044:	5e                   	pop    esi
  507045:	5d                   	pop    ebp
  507046:	5b                   	pop    ebx
  507047:	59                   	pop    ecx
  507048:	c3                   	ret
  507049:	8b 35 d0 a0 91 00    	mov    esi,DWORD PTR ds:0x91a0d0
  50704f:	81 fe d0 a0 91 00    	cmp    esi,0x91a0d0
  507055:	74 7f                	je     0x5070d6
  507057:	8b 6c 24 18          	mov    ebp,DWORD PTR [esp+0x18]
  50705b:	eb 03                	jmp    0x507060
  50705d:	8d 49 00             	lea    ecx,[ecx+0x0]
  507060:	66 83 7e 7c ff       	cmp    WORD PTR [esi+0x7c],0xffff
  507065:	75 09                	jne    0x507070
  507067:	56                   	push   esi
  507068:	e8 93 fc ff ff       	call   0x506d00
  50706d:	83 c4 04             	add    esp,0x4
  507070:	8b 86 80 00 00 00    	mov    eax,DWORD PTR [esi+0x80]
  507076:	8d 8e 80 00 00 00    	lea    ecx,[esi+0x80]
  50707c:	3b c1                	cmp    eax,ecx
  50707e:	74 4c                	je     0x5070cc
  507080:	3b 68 08             	cmp    ebp,DWORD PTR [eax+0x8]
  507083:	74 08                	je     0x50708d
  507085:	8b 00                	mov    eax,DWORD PTR [eax]
  507087:	3b c1                	cmp    eax,ecx
  507089:	75 f5                	jne    0x507080
  50708b:	eb 3f                	jmp    0x5070cc
  50708d:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  507090:	32 db                	xor    bl,bl
  507092:	33 ff                	xor    edi,edi
  507094:	85 c0                	test   eax,eax
  507096:	7e 34                	jle    0x5070cc
  507098:	eb 06                	jmp    0x5070a0
  50709a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5070a0:	8b 56 74             	mov    edx,DWORD PTR [esi+0x74]
  5070a3:	8b 4c fa 04          	mov    ecx,DWORD PTR [edx+edi*8+0x4]
  5070a7:	85 c9                	test   ecx,ecx
  5070a9:	74 0c                	je     0x5070b7
  5070ab:	55                   	push   ebp
  5070ac:	e8 ff e1 ff ff       	call   0x5052b0
  5070b1:	84 c0                	test   al,al
  5070b3:	74 02                	je     0x5070b7
  5070b5:	b3 01                	mov    bl,0x1
  5070b7:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  5070ba:	47                   	inc    edi
  5070bb:	3b f8                	cmp    edi,eax
  5070bd:	7c e1                	jl     0x5070a0
  5070bf:	84 db                	test   bl,bl
  5070c1:	74 09                	je     0x5070cc
  5070c3:	56                   	push   esi
  5070c4:	e8 37 fc ff ff       	call   0x506d00
  5070c9:	83 c4 04             	add    esp,0x4
  5070cc:	8b 36                	mov    esi,DWORD PTR [esi]
  5070ce:	81 fe d0 a0 91 00    	cmp    esi,0x91a0d0
  5070d4:	75 8a                	jne    0x507060
  5070d6:	5f                   	pop    edi
  5070d7:	5e                   	pop    esi
  5070d8:	5d                   	pop    ebp
  5070d9:	5b                   	pop    ebx
  5070da:	59                   	pop    ecx
  5070db:	c3                   	ret
  5070dc:	cc                   	int3
  5070dd:	cc                   	int3
  5070de:	cc                   	int3
  5070df:	cc                   	int3
  5070e0:	51                   	push   ecx
  5070e1:	53                   	push   ebx
  5070e2:	8b 5c 24 0c          	mov    ebx,DWORD PTR [esp+0xc]
  5070e6:	81 3b 10 40 13 80    	cmp    DWORD PTR [ebx],0x80134010
  5070ec:	74 05                	je     0x5070f3
  5070ee:	33 c0                	xor    eax,eax
  5070f0:	5b                   	pop    ebx
  5070f1:	59                   	pop    ecx
  5070f2:	c3                   	ret
  5070f3:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  5070f6:	55                   	push   ebp
  5070f7:	56                   	push   esi
  5070f8:	57                   	push   edi
  5070f9:	8d 7b 08             	lea    edi,[ebx+0x8]
  5070fc:	8d 5c 03 08          	lea    ebx,[ebx+eax*1+0x8]
  507100:	33 f6                	xor    esi,esi
  507102:	3b fb                	cmp    edi,ebx
  507104:	c7 44 24 10 01 00 00 	mov    DWORD PTR [esp+0x10],0x1
  50710b:	00 
  50710c:	0f 83 6b 01 00 00    	jae    0x50727d
  507112:	8b 07                	mov    eax,DWORD PTR [edi]
  507114:	3d 11 40 13 00       	cmp    eax,0x134011
  507119:	75 16                	jne    0x507131
  50711b:	8d 77 17             	lea    esi,[edi+0x17]
  50711e:	83 e6 f0             	and    esi,0xfffffff0
  507121:	8d 86 88 00 00 00    	lea    eax,[esi+0x88]
  507127:	89 00                	mov    DWORD PTR [eax],eax
  507129:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50712c:	e9 35 01 00 00       	jmp    0x507266
  507131:	3d 12 40 13 00       	cmp    eax,0x134012
  507136:	75 39                	jne    0x507171
  507138:	8a 46 0d             	mov    al,BYTE PTR [esi+0xd]
  50713b:	84 c0                	test   al,al
  50713d:	8d 4f 08             	lea    ecx,[edi+0x8]
  507140:	89 4e 2c             	mov    DWORD PTR [esi+0x2c],ecx
  507143:	0f 85 1d 01 00 00    	jne    0x507266
  507149:	8a 46 19             	mov    al,BYTE PTR [esi+0x19]
  50714c:	33 ed                	xor    ebp,ebp
  50714e:	84 c0                	test   al,al
  507150:	0f 8e 10 01 00 00    	jle    0x507266
  507156:	68 28 9e 89 00       	push   0x899e28
  50715b:	e8 90 9a f5 ff       	call   0x460bf0
  507160:	0f be 56 19          	movsx  edx,BYTE PTR [esi+0x19]
  507164:	83 c4 04             	add    esp,0x4
  507167:	45                   	inc    ebp
  507168:	3b ea                	cmp    ebp,edx
  50716a:	7c ea                	jl     0x507156
  50716c:	e9 f5 00 00 00       	jmp    0x507266
  507171:	3d 13 40 13 00       	cmp    eax,0x134013
  507176:	75 0b                	jne    0x507183
  507178:	8d 47 08             	lea    eax,[edi+0x8]
  50717b:	89 46 3c             	mov    DWORD PTR [esi+0x3c],eax
  50717e:	e9 e3 00 00 00       	jmp    0x507266
  507183:	3d 17 40 13 00       	cmp    eax,0x134017
  507188:	75 17                	jne    0x5071a1
  50718a:	8d 4f 08             	lea    ecx,[edi+0x8]
  50718d:	89 8e 84 00 00 00    	mov    DWORD PTR [esi+0x84],ecx
  507193:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  507196:	01 15 8c 51 91 00    	add    DWORD PTR ds:0x91518c,edx
  50719c:	e9 c5 00 00 00       	jmp    0x507266
  5071a1:	3d 18 40 13 00       	cmp    eax,0x134018
  5071a6:	75 29                	jne    0x5071d1
  5071a8:	8b 8e 84 00 00 00    	mov    ecx,DWORD PTR [esi+0x84]
  5071ae:	8d 47 08             	lea    eax,[edi+0x8]
  5071b1:	89 01                	mov    DWORD PTR [ecx],eax
  5071b3:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  5071b6:	8b 86 84 00 00 00    	mov    eax,DWORD PTR [esi+0x84]
  5071bc:	c1 ea 03             	shr    edx,0x3
  5071bf:	66 89 50 08          	mov    WORD PTR [eax+0x8],dx
  5071c3:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  5071c6:	01 0d 8c 51 91 00    	add    DWORD PTR ds:0x91518c,ecx
  5071cc:	e9 95 00 00 00       	jmp    0x507266
  5071d1:	3d 19 40 13 00       	cmp    eax,0x134019
  5071d6:	75 2c                	jne    0x507204
  5071d8:	8b 86 84 00 00 00    	mov    eax,DWORD PTR [esi+0x84]
  5071de:	8d 57 08             	lea    edx,[edi+0x8]
  5071e1:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  5071e4:	8b 8e 84 00 00 00    	mov    ecx,DWORD PTR [esi+0x84]
  5071ea:	b8 ab aa aa aa       	mov    eax,0xaaaaaaab
  5071ef:	f7 67 04             	mul    DWORD PTR [edi+0x4]
  5071f2:	c1 ea 03             	shr    edx,0x3
  5071f5:	66 89 51 0a          	mov    WORD PTR [ecx+0xa],dx
  5071f9:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  5071fc:	01 15 8c 51 91 00    	add    DWORD PTR ds:0x91518c,edx
  507202:	eb 62                	jmp    0x507266
  507204:	3d 1b 40 13 00       	cmp    eax,0x13401b
  507209:	75 14                	jne    0x50721f
  50720b:	8d 47 08             	lea    eax,[edi+0x8]
  50720e:	89 86 90 00 00 00    	mov    DWORD PTR [esi+0x90],eax
  507214:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  507217:	01 0d 90 51 91 00    	add    DWORD PTR ds:0x915190,ecx
  50721d:	eb 47                	jmp    0x507266
  50721f:	3d 1a 40 13 00       	cmp    eax,0x13401a
  507224:	75 29                	jne    0x50724f
  507226:	8d 47 17             	lea    eax,[edi+0x17]
  507229:	8b d0                	mov    edx,eax
  50722b:	83 e2 f0             	and    edx,0xfffffff0
  50722e:	89 96 80 00 00 00    	mov    DWORD PTR [esi+0x80],edx
  507234:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  507237:	83 e0 f0             	and    eax,0xfffffff0
  50723a:	2b c8                	sub    ecx,eax
  50723c:	8d 54 39 08          	lea    edx,[ecx+edi*1+0x8]
  507240:	b8 cd cc cc cc       	mov    eax,0xcccccccd
  507245:	f7 e2                	mul    edx
  507247:	c1 ea 06             	shr    edx,0x6
  50724a:	88 56 1b             	mov    BYTE PTR [esi+0x1b],dl
  50724d:	eb 17                	jmp    0x507266
  50724f:	3d 00 41 13 80       	cmp    eax,0x80134100
  507254:	75 10                	jne    0x507266
  507256:	57                   	push   edi
  507257:	8b ce                	mov    ecx,esi
  507259:	e8 82 cc 1d 00       	call   0x6e3ee0
  50725e:	85 c0                	test   eax,eax
  507260:	75 04                	jne    0x507266
  507262:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  507266:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  507269:	8d 7c 07 08          	lea    edi,[edi+eax*1+0x8]
  50726d:	3b fb                	cmp    edi,ebx
  50726f:	0f 82 9d fe ff ff    	jb     0x507112
  507275:	85 f6                	test   esi,esi
  507277:	74 04                	je     0x50727d
  507279:	c6 46 0d 01          	mov    BYTE PTR [esi+0xd],0x1
  50727d:	8b 6c 24 1c          	mov    ebp,DWORD PTR [esp+0x1c]
  507281:	8b ce                	mov    ecx,esi
  507283:	66 c7 45 7c ff ff    	mov    WORD PTR [ebp+0x7c],0xffff
  507289:	e8 42 df ff ff       	call   0x5051d0
  50728e:	0f be 46 1a          	movsx  eax,BYTE PTR [esi+0x1a]
  507292:	85 c0                	test   eax,eax
  507294:	8b 4e 3c             	mov    ecx,DWORD PTR [esi+0x3c]
  507297:	7e 38                	jle    0x5072d1
  507299:	ba 70 c1 91 00       	mov    edx,0x91c170
  50729e:	83 ea 04             	sub    edx,0x4
  5072a1:	8b f8                	mov    edi,eax
  5072a3:	a1 70 c1 91 00       	mov    eax,ds:0x91c170
  5072a8:	85 c0                	test   eax,eax
  5072aa:	74 05                	je     0x5072b1
  5072ac:	83 c0 fc             	add    eax,0xfffffffc
  5072af:	eb 02                	jmp    0x5072b3
  5072b1:	33 c0                	xor    eax,eax
  5072b3:	3b c2                	cmp    eax,edx
  5072b5:	74 0c                	je     0x5072c3
  5072b7:	8b 58 0c             	mov    ebx,DWORD PTR [eax+0xc]
  5072ba:	3b 19                	cmp    ebx,DWORD PTR [ecx]
  5072bc:	74 0a                	je     0x5072c8
  5072be:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  5072c1:	eb e5                	jmp    0x5072a8
  5072c3:	a1 e8 23 8f 00       	mov    eax,ds:0x8f23e8
  5072c8:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  5072cb:	83 c1 08             	add    ecx,0x8
  5072ce:	4f                   	dec    edi
  5072cf:	75 d2                	jne    0x5072a3
  5072d1:	a1 60 58 92 00       	mov    eax,ds:0x925860
  5072d6:	85 c0                	test   eax,eax
  5072d8:	75 3c                	jne    0x507316
  5072da:	f6 46 0e 10          	test   BYTE PTR [esi+0xe],0x10
  5072de:	75 36                	jne    0x507316
  5072e0:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  5072e3:	6a 00                	push   0x0
  5072e5:	50                   	push   eax
  5072e6:	e8 05 a6 ff ff       	call   0x5018f0
  5072eb:	83 c4 08             	add    esp,0x8
  5072ee:	85 c0                	test   eax,eax
  5072f0:	74 24                	je     0x507316
  5072f2:	b9 00 01 00 00       	mov    ecx,0x100
  5072f7:	66 09 4e 0e          	or     WORD PTR [esi+0xe],cx
  5072fb:	66 09 48 0e          	or     WORD PTR [eax+0xe],cx
  5072ff:	8b 0d d8 5f 91 00    	mov    ecx,DWORD PTR ds:0x915fd8
  507305:	85 c9                	test   ecx,ecx
  507307:	75 0d                	jne    0x507316
  507309:	b9 00 02 00 00       	mov    ecx,0x200
  50730e:	66 09 4e 0e          	or     WORD PTR [esi+0xe],cx
  507312:	66 09 48 0e          	or     WORD PTR [eax+0xe],cx
  507316:	8b ce                	mov    ecx,esi
  507318:	e8 13 71 1b 00       	call   0x6be430
  50731d:	85 c0                	test   eax,eax
  50731f:	75 04                	jne    0x507325
  507321:	33 ff                	xor    edi,edi
  507323:	eb 04                	jmp    0x507329
  507325:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  507329:	8b 4d 0c             	mov    ecx,DWORD PTR [ebp+0xc]
  50732c:	8b 55 74             	mov    edx,DWORD PTR [ebp+0x74]
  50732f:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  507332:	6a 08                	push   0x8
  507334:	6a 00                	push   0x0
  507336:	51                   	push   ecx
  507337:	52                   	push   edx
  507338:	50                   	push   eax
  507339:	e8 d2 3e ff ff       	call   0x4fb210
  50733e:	83 c4 14             	add    esp,0x14
  507341:	85 ff                	test   edi,edi
  507343:	74 3e                	je     0x507383
  507345:	85 c0                	test   eax,eax
  507347:	74 03                	je     0x50734c
  507349:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50734c:	8b 0d 74 6a 91 00    	mov    ecx,DWORD PTR ds:0x916a74
  507352:	8d 46 04             	lea    eax,[esi+0x4]
  507355:	89 01                	mov    DWORD PTR [ecx],eax
  507357:	a3 74 6a 91 00       	mov    ds:0x916a74,eax
  50735c:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50735f:	c7 00 70 6a 91 00    	mov    DWORD PTR [eax],0x916a70
  507365:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  507368:	8b 1d d8 75 91 00    	mov    ebx,DWORD PTR ds:0x9175d8
  50736e:	25 ff 1f 00 00       	and    eax,0x1fff
  507373:	43                   	inc    ebx
  507374:	05 dc 75 91 00       	add    eax,0x9175dc
  507379:	89 1d d8 75 91 00    	mov    DWORD PTR ds:0x9175d8,ebx
  50737f:	fe 00                	inc    BYTE PTR [eax]
  507381:	eb 24                	jmp    0x5073a7
  507383:	85 c0                	test   eax,eax
  507385:	74 07                	je     0x50738e
  507387:	c7 40 04 00 00 00 00 	mov    DWORD PTR [eax+0x4],0x0
  50738e:	8b 0d 6c c1 91 00    	mov    ecx,DWORD PTR ds:0x91c16c
  507394:	8d 46 04             	lea    eax,[esi+0x4]
  507397:	89 01                	mov    DWORD PTR [ecx],eax
  507399:	a3 6c c1 91 00       	mov    ds:0x91c16c,eax
  50739e:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5073a1:	c7 00 68 c1 91 00    	mov    DWORD PTR [eax],0x91c168
  5073a7:	8b 0d 84 51 91 00    	mov    ecx,DWORD PTR ds:0x915184
  5073ad:	a1 88 51 91 00       	mov    eax,ds:0x915188
  5073b2:	41                   	inc    ecx
  5073b3:	89 0d 84 51 91 00    	mov    DWORD PTR ds:0x915184,ecx
  5073b9:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  5073bd:	c7 05 e0 5f 91 00 01 	mov    DWORD PTR ds:0x915fe0,0x1
  5073c4:	00 00 00 
  5073c7:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  5073ca:	03 c2                	add    eax,edx
  5073cc:	5f                   	pop    edi
  5073cd:	a3 88 51 91 00       	mov    ds:0x915188,eax
  5073d2:	8b c6                	mov    eax,esi
  5073d4:	5e                   	pop    esi
  5073d5:	5d                   	pop    ebp
  5073d6:	5b                   	pop    ebx
  5073d7:	59                   	pop    ecx
  5073d8:	c3                   	ret
  5073d9:	cc                   	int3
  5073da:	cc                   	int3
  5073db:	cc                   	int3
  5073dc:	cc                   	int3
  5073dd:	cc                   	int3
  5073de:	cc                   	int3
  5073df:	cc                   	int3
  5073e0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5073e4:	81 38 01 40 13 80    	cmp    DWORD PTR [eax],0x80134001
  5073ea:	74 03                	je     0x5073ef
  5073ec:	33 c0                	xor    eax,eax
  5073ee:	c3                   	ret
  5073ef:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5073f2:	53                   	push   ebx
  5073f3:	56                   	push   esi
  5073f4:	57                   	push   edi
  5073f5:	8d 70 08             	lea    esi,[eax+0x8]
  5073f8:	8d 5c 01 08          	lea    ebx,[ecx+eax*1+0x8]
  5073fc:	33 ff                	xor    edi,edi
  5073fe:	3b f3                	cmp    esi,ebx
  507400:	73 56                	jae    0x507458
  507402:	8b 06                	mov    eax,DWORD PTR [esi]
  507404:	3d 02 40 13 00       	cmp    eax,0x134002
  507409:	75 24                	jne    0x50742f
  50740b:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50740e:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  507411:	8d 7e 08             	lea    edi,[esi+0x8]
  507414:	89 01                	mov    DWORD PTR [ecx],eax
  507416:	57                   	push   edi
  507417:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50741a:	e8 71 f8 ff ff       	call   0x506c90
  50741f:	a1 80 51 91 00       	mov    eax,ds:0x915180
  507424:	83 c4 04             	add    esp,0x4
  507427:	48                   	dec    eax
  507428:	a3 80 51 91 00       	mov    ds:0x915180,eax
  50742d:	eb 1e                	jmp    0x50744d
  50742f:	3d 03 40 13 00       	cmp    eax,0x134003
  507434:	74 17                	je     0x50744d
  507436:	3d 04 40 13 00       	cmp    eax,0x134004
  50743b:	74 10                	je     0x50744d
  50743d:	3d 08 40 13 80       	cmp    eax,0x80134008
  507442:	75 09                	jne    0x50744d
  507444:	56                   	push   esi
  507445:	e8 46 70 1b 00       	call   0x6be490
  50744a:	83 c4 04             	add    esp,0x4
  50744d:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  507450:	8d 74 16 08          	lea    esi,[esi+edx*1+0x8]
  507454:	3b f3                	cmp    esi,ebx
  507456:	72 aa                	jb     0x507402
  507458:	8b c7                	mov    eax,edi
  50745a:	5f                   	pop    edi
  50745b:	5e                   	pop    esi
  50745c:	5b                   	pop    ebx
  50745d:	c3                   	ret
  50745e:	cc                   	int3
  50745f:	cc                   	int3
  507460:	53                   	push   ebx
  507461:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  507465:	81 3b 10 40 13 80    	cmp    DWORD PTR [ebx],0x80134010
  50746b:	0f 85 29 01 00 00    	jne    0x50759a
  507471:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  507474:	55                   	push   ebp
  507475:	56                   	push   esi
  507476:	57                   	push   edi
  507477:	8d 73 08             	lea    esi,[ebx+0x8]
  50747a:	8d 6c 03 08          	lea    ebp,[ebx+eax*1+0x8]
  50747e:	33 ff                	xor    edi,edi
  507480:	3b f5                	cmp    esi,ebp
  507482:	0f 83 88 00 00 00    	jae    0x507510
  507488:	8b 0d 8c 51 91 00    	mov    ecx,DWORD PTR ds:0x91518c
  50748e:	8b ff                	mov    edi,edi
  507490:	8b 06                	mov    eax,DWORD PTR [esi]
  507492:	3d 11 40 13 00       	cmp    eax,0x134011
  507497:	75 08                	jne    0x5074a1
  507499:	8d 7e 17             	lea    edi,[esi+0x17]
  50749c:	83 e7 f0             	and    edi,0xfffffff0
  50749f:	eb 64                	jmp    0x507505
  5074a1:	3d 17 40 13 00       	cmp    eax,0x134017
  5074a6:	75 0b                	jne    0x5074b3
  5074a8:	2b 4e 04             	sub    ecx,DWORD PTR [esi+0x4]
  5074ab:	89 0d 8c 51 91 00    	mov    DWORD PTR ds:0x91518c,ecx
  5074b1:	eb 52                	jmp    0x507505
  5074b3:	3d 18 40 13 00       	cmp    eax,0x134018
  5074b8:	75 0b                	jne    0x5074c5
  5074ba:	2b 4e 04             	sub    ecx,DWORD PTR [esi+0x4]
  5074bd:	89 0d 8c 51 91 00    	mov    DWORD PTR ds:0x91518c,ecx
  5074c3:	eb 40                	jmp    0x507505
  5074c5:	3d 19 40 13 00       	cmp    eax,0x134019
  5074ca:	75 0b                	jne    0x5074d7
  5074cc:	2b 4e 04             	sub    ecx,DWORD PTR [esi+0x4]
  5074cf:	89 0d 8c 51 91 00    	mov    DWORD PTR ds:0x91518c,ecx
  5074d5:	eb 2e                	jmp    0x507505
  5074d7:	3d 1b 40 13 00       	cmp    eax,0x13401b
  5074dc:	75 0b                	jne    0x5074e9
  5074de:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  5074e1:	29 15 90 51 91 00    	sub    DWORD PTR ds:0x915190,edx
  5074e7:	eb 1c                	jmp    0x507505
  5074e9:	3d 1a 40 13 00       	cmp    eax,0x13401a
  5074ee:	74 15                	je     0x507505
  5074f0:	3d 00 41 13 80       	cmp    eax,0x80134100
  5074f5:	75 0e                	jne    0x507505
  5074f7:	56                   	push   esi
  5074f8:	8b cf                	mov    ecx,edi
  5074fa:	e8 01 34 1d 00       	call   0x6da900
  5074ff:	8b 0d 8c 51 91 00    	mov    ecx,DWORD PTR ds:0x91518c
  507505:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507508:	8d 74 06 08          	lea    esi,[esi+eax*1+0x8]
  50750c:	3b f5                	cmp    esi,ebp
  50750e:	72 80                	jb     0x507490
  507510:	8b 74 24 18          	mov    esi,DWORD PTR [esp+0x18]
  507514:	85 f6                	test   esi,esi
  507516:	74 3f                	je     0x507557
  507518:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  50751b:	8b 56 74             	mov    edx,DWORD PTR [esi+0x74]
  50751e:	8b 47 10             	mov    eax,DWORD PTR [edi+0x10]
  507521:	6a 08                	push   0x8
  507523:	6a 00                	push   0x0
  507525:	51                   	push   ecx
  507526:	52                   	push   edx
  507527:	50                   	push   eax
  507528:	e8 e3 3c ff ff       	call   0x4fb210
  50752d:	83 c4 14             	add    esp,0x14
  507530:	85 c0                	test   eax,eax
  507532:	74 23                	je     0x507557
  507534:	c7 40 04 00 00 00 00 	mov    DWORD PTR [eax+0x4],0x0
  50753b:	8b 47 10             	mov    eax,DWORD PTR [edi+0x10]
  50753e:	8b 0d d8 75 91 00    	mov    ecx,DWORD PTR ds:0x9175d8
  507544:	49                   	dec    ecx
  507545:	25 ff 1f 00 00       	and    eax,0x1fff
  50754a:	05 dc 75 91 00       	add    eax,0x9175dc
  50754f:	89 0d d8 75 91 00    	mov    DWORD PTR ds:0x9175d8,ecx
  507555:	fe 08                	dec    BYTE PTR [eax]
  507557:	57                   	push   edi
  507558:	66 c7 46 7c ff ff    	mov    WORD PTR [esi+0x7c],0xffff
  50755e:	e8 ed f5 ff ff       	call   0x506b50
  507563:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  507566:	8b 7f 08             	mov    edi,DWORD PTR [edi+0x8]
  507569:	89 07                	mov    DWORD PTR [edi],eax
  50756b:	89 78 04             	mov    DWORD PTR [eax+0x4],edi
  50756e:	8b 0d 84 51 91 00    	mov    ecx,DWORD PTR ds:0x915184
  507574:	a1 88 51 91 00       	mov    eax,ds:0x915188
  507579:	83 c4 04             	add    esp,0x4
  50757c:	49                   	dec    ecx
  50757d:	c7 05 e0 5f 91 00 01 	mov    DWORD PTR ds:0x915fe0,0x1
  507584:	00 00 00 
  507587:	89 0d 84 51 91 00    	mov    DWORD PTR ds:0x915184,ecx
  50758d:	8b 4b 04             	mov    ecx,DWORD PTR [ebx+0x4]
  507590:	5f                   	pop    edi
  507591:	2b c1                	sub    eax,ecx
  507593:	5e                   	pop    esi
  507594:	a3 88 51 91 00       	mov    ds:0x915188,eax
  507599:	5d                   	pop    ebp
  50759a:	5b                   	pop    ebx
  50759b:	c3                   	ret
  50759c:	cc                   	int3
  50759d:	cc                   	int3
  50759e:	cc                   	int3
  50759f:	cc                   	int3
  5075a0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5075a4:	81 38 00 40 13 80    	cmp    DWORD PTR [eax],0x80134000
  5075aa:	74 03                	je     0x5075af
  5075ac:	33 c0                	xor    eax,eax
  5075ae:	c3                   	ret
  5075af:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5075b2:	53                   	push   ebx
  5075b3:	56                   	push   esi
  5075b4:	57                   	push   edi
  5075b5:	8d 70 08             	lea    esi,[eax+0x8]
  5075b8:	8d 5c 01 08          	lea    ebx,[ecx+eax*1+0x8]
  5075bc:	33 ff                	xor    edi,edi
  5075be:	3b f3                	cmp    esi,ebx
  5075c0:	73 4c                	jae    0x50760e
  5075c2:	8b 06                	mov    eax,DWORD PTR [esi]
  5075c4:	3d 01 40 13 80       	cmp    eax,0x80134001
  5075c9:	75 1a                	jne    0x5075e5
  5075cb:	85 ff                	test   edi,edi
  5075cd:	74 09                	je     0x5075d8
  5075cf:	57                   	push   edi
  5075d0:	e8 7b da ff ff       	call   0x505050
  5075d5:	83 c4 04             	add    esp,0x4
  5075d8:	56                   	push   esi
  5075d9:	e8 82 a1 ff ff       	call   0x501760
  5075de:	83 c4 04             	add    esp,0x4
  5075e1:	8b f8                	mov    edi,eax
  5075e3:	eb 11                	jmp    0x5075f6
  5075e5:	3d 10 40 13 80       	cmp    eax,0x80134010
  5075ea:	75 0a                	jne    0x5075f6
  5075ec:	57                   	push   edi
  5075ed:	56                   	push   esi
  5075ee:	e8 ed fa ff ff       	call   0x5070e0
  5075f3:	83 c4 08             	add    esp,0x8
  5075f6:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  5075f9:	8d 74 16 08          	lea    esi,[esi+edx*1+0x8]
  5075fd:	3b f3                	cmp    esi,ebx
  5075ff:	72 c1                	jb     0x5075c2
  507601:	85 ff                	test   edi,edi
  507603:	74 09                	je     0x50760e
  507605:	57                   	push   edi
  507606:	e8 45 da ff ff       	call   0x505050
  50760b:	83 c4 04             	add    esp,0x4
  50760e:	5f                   	pop    edi
  50760f:	5e                   	pop    esi
  507610:	b8 01 00 00 00       	mov    eax,0x1
  507615:	5b                   	pop    ebx
  507616:	c3                   	ret
  507617:	cc                   	int3
  507618:	cc                   	int3
  507619:	cc                   	int3
  50761a:	cc                   	int3
  50761b:	cc                   	int3
  50761c:	cc                   	int3
  50761d:	cc                   	int3
  50761e:	cc                   	int3
  50761f:	cc                   	int3
  507620:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507624:	81 38 00 40 13 80    	cmp    DWORD PTR [eax],0x80134000
  50762a:	74 03                	je     0x50762f
  50762c:	33 c0                	xor    eax,eax
  50762e:	c3                   	ret
  50762f:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  507632:	53                   	push   ebx
  507633:	56                   	push   esi
  507634:	57                   	push   edi
  507635:	8d 70 08             	lea    esi,[eax+0x8]
  507638:	8d 5c 01 08          	lea    ebx,[ecx+eax*1+0x8]
  50763c:	33 ff                	xor    edi,edi
  50763e:	3b f3                	cmp    esi,ebx
  507640:	73 32                	jae    0x507674
  507642:	8b 06                	mov    eax,DWORD PTR [esi]
  507644:	3d 01 40 13 80       	cmp    eax,0x80134001
  507649:	75 0d                	jne    0x507658
  50764b:	56                   	push   esi
  50764c:	e8 8f fd ff ff       	call   0x5073e0
  507651:	83 c4 04             	add    esp,0x4
  507654:	8b f8                	mov    edi,eax
  507656:	eb 11                	jmp    0x507669
  507658:	3d 10 40 13 80       	cmp    eax,0x80134010
  50765d:	75 0a                	jne    0x507669
  50765f:	57                   	push   edi
  507660:	56                   	push   esi
  507661:	e8 fa fd ff ff       	call   0x507460
  507666:	83 c4 08             	add    esp,0x8
  507669:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  50766c:	8d 74 16 08          	lea    esi,[esi+edx*1+0x8]
  507670:	3b f3                	cmp    esi,ebx
  507672:	72 ce                	jb     0x507642
  507674:	5f                   	pop    edi
  507675:	5e                   	pop    esi
  507676:	b8 01 00 00 00       	mov    eax,0x1
  50767b:	5b                   	pop    ebx
  50767c:	c3                   	ret
  50767d:	cc                   	int3
  50767e:	cc                   	int3
  50767f:	cc                   	int3
  507680:	56                   	push   esi
  507681:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  507685:	81 3e 10 40 13 80    	cmp    DWORD PTR [esi],0x80134010
  50768b:	57                   	push   edi
  50768c:	74 1a                	je     0x5076a8
  50768e:	56                   	push   esi
  50768f:	e8 ec 32 14 00       	call   0x64a980
  507694:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507697:	8d 4c 30 08          	lea    ecx,[eax+esi*1+0x8]
  50769b:	51                   	push   ecx
  50769c:	8d 56 08             	lea    edx,[esi+0x8]
  50769f:	52                   	push   edx
  5076a0:	e8 eb 32 14 00       	call   0x64a990
  5076a5:	83 c4 0c             	add    esp,0xc
  5076a8:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  5076ac:	8b 47 3c             	mov    eax,DWORD PTR [edi+0x3c]
  5076af:	50                   	push   eax
  5076b0:	56                   	push   esi
  5076b1:	e8 2a fa ff ff       	call   0x5070e0
  5076b6:	8b 4f 3c             	mov    ecx,DWORD PTR [edi+0x3c]
  5076b9:	51                   	push   ecx
  5076ba:	e8 91 d9 ff ff       	call   0x505050
  5076bf:	83 c4 0c             	add    esp,0xc
  5076c2:	5f                   	pop    edi
  5076c3:	5e                   	pop    esi
  5076c4:	c3                   	ret
  5076c5:	cc                   	int3
  5076c6:	cc                   	int3
  5076c7:	cc                   	int3
  5076c8:	cc                   	int3
  5076c9:	cc                   	int3
  5076ca:	cc                   	int3
  5076cb:	cc                   	int3
  5076cc:	cc                   	int3
  5076cd:	cc                   	int3
  5076ce:	cc                   	int3
  5076cf:	cc                   	int3
  5076d0:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  5076d4:	8b 00                	mov    eax,DWORD PTR [eax]
  5076d6:	6a 00                	push   0x0
  5076d8:	50                   	push   eax
  5076d9:	e8 12 a2 ff ff       	call   0x5018f0
  5076de:	83 c4 08             	add    esp,0x8
  5076e1:	85 c0                	test   eax,eax
  5076e3:	74 15                	je     0x5076fa
  5076e5:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  5076e9:	8b 51 3c             	mov    edx,DWORD PTR [ecx+0x3c]
  5076ec:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5076f0:	52                   	push   edx
  5076f1:	50                   	push   eax
  5076f2:	e8 69 fd ff ff       	call   0x507460
  5076f7:	83 c4 08             	add    esp,0x8
  5076fa:	c3                   	ret
  5076fb:	cc                   	int3
  5076fc:	cc                   	int3
  5076fd:	cc                   	int3
  5076fe:	cc                   	int3
  5076ff:	cc                   	int3
  507700:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  507704:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  507708:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50770c:	50                   	push   eax
  50770d:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  507711:	51                   	push   ecx
  507712:	52                   	push   edx
  507713:	50                   	push   eax
  507714:	b9 60 a0 91 00       	mov    ecx,0x91a060
  507719:	e8 12 f2 ff ff       	call   0x506930
  50771e:	f7 d8                	neg    eax
  507720:	1b c0                	sbb    eax,eax
  507722:	f7 d8                	neg    eax
  507724:	c3                   	ret
  507725:	cc                   	int3
  507726:	cc                   	int3
  507727:	cc                   	int3
  507728:	cc                   	int3
  507729:	cc                   	int3
  50772a:	cc                   	int3
  50772b:	cc                   	int3
  50772c:	cc                   	int3
  50772d:	cc                   	int3
  50772e:	cc                   	int3
  50772f:	cc                   	int3
  507730:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507734:	50                   	push   eax
  507735:	b9 60 a0 91 00       	mov    ecx,0x91a060
  50773a:	e8 21 f3 ff ff       	call   0x506a60
  50773f:	c3                   	ret
  507740:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507744:	8b 48 1c             	mov    ecx,DWORD PTR [eax+0x1c]
  507747:	89 4c 24 04          	mov    DWORD PTR [esp+0x4],ecx
  50774b:	e9 90 fc ff ff       	jmp    0x5073e0
  507750:	8b c1                	mov    eax,ecx
  507752:	8d 50 58             	lea    edx,[eax+0x58]
  507755:	89 12                	mov    DWORD PTR [edx],edx
  507757:	89 52 04             	mov    DWORD PTR [edx+0x4],edx
  50775a:	c3                   	ret
  50775b:	cc                   	int3
  50775c:	cc                   	int3
  50775d:	cc                   	int3
  50775e:	cc                   	int3
  50775f:	cc                   	int3
  507760:	83 c1 58             	add    ecx,0x58
  507763:	e9 98 eb ff ff       	jmp    0x506300
  507768:	cc                   	int3
  507769:	cc                   	int3
  50776a:	cc                   	int3
  50776b:	cc                   	int3
  50776c:	cc                   	int3
  50776d:	cc                   	int3
  50776e:	cc                   	int3
  50776f:	cc                   	int3
  507770:	83 ec 08             	sub    esp,0x8
  507773:	55                   	push   ebp
  507774:	57                   	push   edi
  507775:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  507779:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50777c:	b8 01 00 00 00       	mov    eax,0x1
  507781:	d3 e0                	shl    eax,cl
  507783:	33 ed                	xor    ebp,ebp
  507785:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  507789:	a1 18 60 91 00       	mov    eax,ds:0x916018
  50778e:	85 c0                	test   eax,eax
  507790:	0f 8e 41 01 00 00    	jle    0x5078d7
  507796:	53                   	push   ebx
  507797:	56                   	push   esi
  507798:	be a4 6a 91 00       	mov    esi,0x916aa4
  50779d:	8d 49 00             	lea    ecx,[ecx+0x0]
  5077a0:	8a 1e                	mov    bl,BYTE PTR [esi]
  5077a2:	80 fb 12             	cmp    bl,0x12
  5077a5:	c7 44 24 1c 00 00 80 	mov    DWORD PTR [esp+0x1c],0x3f800000
  5077ac:	3f 
  5077ad:	75 0d                	jne    0x5077bc
  5077af:	a1 1c 60 91 00       	mov    eax,ds:0x91601c
  5077b4:	85 c0                	test   eax,eax
  5077b6:	0f 84 08 01 00 00    	je     0x5078c4
  5077bc:	d9 46 e4             	fld    DWORD PTR [esi-0x1c]
  5077bf:	e8 bc d3 2b 00       	call   0x7c4b80
  5077c4:	99                   	cdq
  5077c5:	b9 03 00 00 00       	mov    ecx,0x3
  5077ca:	f7 f9                	idiv   ecx
  5077cc:	85 d2                	test   edx,edx
  5077ce:	7d 02                	jge    0x5077d2
  5077d0:	f7 da                	neg    edx
  5077d2:	80 fb 11             	cmp    bl,0x11
  5077d5:	75 0f                	jne    0x5077e6
  5077d7:	8b 04 95 1c 60 91 00 	mov    eax,DWORD PTR [edx*4+0x91601c]
  5077de:	85 c0                	test   eax,eax
  5077e0:	0f 84 de 00 00 00    	je     0x5078c4
  5077e6:	80 fb 13             	cmp    bl,0x13
  5077e9:	75 0d                	jne    0x5077f8
  5077eb:	a1 24 60 91 00       	mov    eax,ds:0x916024
  5077f0:	85 c0                	test   eax,eax
  5077f2:	0f 84 cc 00 00 00    	je     0x5078c4
  5077f8:	80 fb 15             	cmp    bl,0x15
  5077fb:	75 44                	jne    0x507841
  5077fd:	a1 b8 96 91 00       	mov    eax,ds:0x9196b8
  507802:	85 c0                	test   eax,eax
  507804:	c7 44 24 10 00 00 80 	mov    DWORD PTR [esp+0x10],0x3f800000
  50780b:	3f 
  50780c:	74 10                	je     0x50781e
  50780e:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  507814:	d8 a0 90 02 00 00    	fsub   DWORD PTR [eax+0x290]
  50781a:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  50781e:	6a 01                	push   0x1
  507820:	68 50 96 91 00       	push   0x919650
  507825:	e8 b6 57 23 00       	call   0x73cfe0
  50782a:	83 c4 08             	add    esp,0x8
  50782d:	85 c0                	test   eax,eax
  50782f:	74 08                	je     0x507839
  507831:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  507837:	eb 04                	jmp    0x50783d
  507839:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  50783d:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  507841:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  507845:	85 14 ad a8 5a 91 00 	test   DWORD PTR [ebp*4+0x915aa8],edx
  50784c:	75 76                	jne    0x5078c4
  50784e:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  507851:	83 f8 03             	cmp    eax,0x3
  507854:	74 4a                	je     0x5078a0
  507856:	83 f8 12             	cmp    eax,0x12
  507859:	7c 05                	jl     0x507860
  50785b:	83 f8 17             	cmp    eax,0x17
  50785e:	7e 40                	jle    0x5078a0
  507860:	83 f8 04             	cmp    eax,0x4
  507863:	68 00 00 80 3f       	push   0x3f800000
  507868:	6a 00                	push   0x0
  50786a:	6a 00                	push   0x0
  50786c:	74 1e                	je     0x50788c
  50786e:	33 c9                	xor    ecx,ecx
  507870:	83 f8 01             	cmp    eax,0x1
  507873:	0f 95 c1             	setne  cl
  507876:	8d 56 d4             	lea    edx,[esi-0x2c]
  507879:	83 c1 03             	add    ecx,0x3
  50787c:	51                   	push   ecx
  50787d:	6a 00                	push   0x0
  50787f:	68 00 00 80 3f       	push   0x3f800000
  507884:	68 b0 7a 98 00       	push   0x987ab0
  507889:	52                   	push   edx
  50788a:	eb 2f                	jmp    0x5078bb
  50788c:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  507890:	6a 02                	push   0x2
  507892:	6a 02                	push   0x2
  507894:	50                   	push   eax
  507895:	68 b0 7a 98 00       	push   0x987ab0
  50789a:	8d 4e d4             	lea    ecx,[esi-0x2c]
  50789d:	51                   	push   ecx
  50789e:	eb 1b                	jmp    0x5078bb
  5078a0:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  5078a4:	68 00 00 80 3f       	push   0x3f800000
  5078a9:	6a 00                	push   0x0
  5078ab:	6a 00                	push   0x0
  5078ad:	6a 01                	push   0x1
  5078af:	6a 00                	push   0x0
  5078b1:	52                   	push   edx
  5078b2:	68 b0 7a 98 00       	push   0x987ab0
  5078b7:	8d 46 d4             	lea    eax,[esi-0x2c]
  5078ba:	50                   	push   eax
  5078bb:	57                   	push   edi
  5078bc:	e8 bf da ff ff       	call   0x505380
  5078c1:	83 c4 24             	add    esp,0x24
  5078c4:	a1 18 60 91 00       	mov    eax,ds:0x916018
  5078c9:	45                   	inc    ebp
  5078ca:	83 c6 30             	add    esi,0x30
  5078cd:	3b e8                	cmp    ebp,eax
  5078cf:	0f 8c cb fe ff ff    	jl     0x5077a0
  5078d5:	5e                   	pop    esi
  5078d6:	5b                   	pop    ebx
  5078d7:	5f                   	pop    edi
  5078d8:	5d                   	pop    ebp
  5078d9:	83 c4 08             	add    esp,0x8
  5078dc:	c3                   	ret
  5078dd:	cc                   	int3
  5078de:	cc                   	int3
  5078df:	cc                   	int3
  5078e0:	6a ff                	push   0xffffffff
  5078e2:	68 8b de 86 00       	push   0x86de8b
  5078e7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  5078ed:	50                   	push   eax
  5078ee:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  5078f5:	83 ec 10             	sub    esp,0x10
  5078f8:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  5078fc:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  5078ff:	53                   	push   ebx
  507900:	55                   	push   ebp
  507901:	56                   	push   esi
  507902:	57                   	push   edi
  507903:	33 ff                	xor    edi,edi
  507905:	8d 70 08             	lea    esi,[eax+0x8]
  507908:	8d 5c 01 08          	lea    ebx,[ecx+eax*1+0x8]
  50790c:	33 ed                	xor    ebp,ebp
  50790e:	3b f3                	cmp    esi,ebx
  507910:	89 7c 24 18          	mov    DWORD PTR [esp+0x18],edi
  507914:	89 7c 24 1c          	mov    DWORD PTR [esp+0x1c],edi
  507918:	89 7c 24 10          	mov    DWORD PTR [esp+0x10],edi
  50791c:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  507920:	74 7e                	je     0x5079a0
  507922:	8b 06                	mov    eax,DWORD PTR [esi]
  507924:	3d 01 00 31 33       	cmp    eax,0x33310001
  507929:	75 05                	jne    0x507930
  50792b:	8d 7e 08             	lea    edi,[esi+0x8]
  50792e:	eb 65                	jmp    0x507995
  507930:	3d 02 00 31 33       	cmp    eax,0x33310002
  507935:	75 12                	jne    0x507949
  507937:	8d 56 08             	lea    edx,[esi+0x8]
  50793a:	89 57 74             	mov    DWORD PTR [edi+0x74],edx
  50793d:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507940:	c1 e8 03             	shr    eax,0x3
  507943:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  507947:	eb 4c                	jmp    0x507995
  507949:	3d 03 00 31 33       	cmp    eax,0x33310003
  50794e:	75 08                	jne    0x507958
  507950:	8d 46 08             	lea    eax,[esi+0x8]
  507953:	89 47 78             	mov    DWORD PTR [edi+0x78],eax
  507956:	eb 3d                	jmp    0x507995
  507958:	3d 04 00 31 33       	cmp    eax,0x33310004
  50795d:	75 20                	jne    0x50797f
  50795f:	8d 4e 08             	lea    ecx,[esi+0x8]
  507962:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  507966:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  507969:	b8 85 10 42 08       	mov    eax,0x8421085
  50796e:	f7 e1                	mul    ecx
  507970:	2b ca                	sub    ecx,edx
  507972:	d1 e9                	shr    ecx,1
  507974:	03 ca                	add    ecx,edx
  507976:	c1 e9 06             	shr    ecx,0x6
  507979:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  50797d:	eb 16                	jmp    0x507995
  50797f:	3d 05 00 31 33       	cmp    eax,0x33310005
  507984:	75 0f                	jne    0x507995
  507986:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507989:	8d 56 08             	lea    edx,[esi+0x8]
  50798c:	c1 e8 05             	shr    eax,0x5
  50798f:	89 54 24 1c          	mov    DWORD PTR [esp+0x1c],edx
  507993:	8b e8                	mov    ebp,eax
  507995:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507998:	8d 74 06 08          	lea    esi,[esi+eax*1+0x8]
  50799c:	3b f3                	cmp    esi,ebx
  50799e:	75 82                	jne    0x507922
  5079a0:	39 6c 24 10          	cmp    DWORD PTR [esp+0x10],ebp
  5079a4:	c7 47 6c 01 00 00 00 	mov    DWORD PTR [edi+0x6c],0x1
  5079ab:	74 15                	je     0x5079c2
  5079ad:	5f                   	pop    edi
  5079ae:	5e                   	pop    esi
  5079af:	5d                   	pop    ebp
  5079b0:	33 c0                	xor    eax,eax
  5079b2:	5b                   	pop    ebx
  5079b3:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  5079b7:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  5079be:	83 c4 1c             	add    esp,0x1c
  5079c1:	c3                   	ret
  5079c2:	8b 0d 44 60 91 00    	mov    ecx,DWORD PTR ds:0x916044
  5079c8:	51                   	push   ecx
  5079c9:	e8 a2 c2 f5 ff       	call   0x463c70
  5079ce:	8b f0                	mov    esi,eax
  5079d0:	83 c4 04             	add    esp,0x4
  5079d3:	89 74 24 30          	mov    DWORD PTR [esp+0x30],esi
  5079d7:	33 ed                	xor    ebp,ebp
  5079d9:	3b f5                	cmp    esi,ebp
  5079db:	89 6c 24 28          	mov    DWORD PTR [esp+0x28],ebp
  5079df:	74 60                	je     0x507a41
  5079e1:	8d 47 04             	lea    eax,[edi+0x4]
  5079e4:	3b c5                	cmp    eax,ebp
  5079e6:	8d 5f 20             	lea    ebx,[edi+0x20]
  5079e9:	75 05                	jne    0x5079f0
  5079eb:	b8 10 9e 89 00       	mov    eax,0x899e10
  5079f0:	3b dd                	cmp    ebx,ebp
  5079f2:	75 05                	jne    0x5079f9
  5079f4:	bb 10 9e 89 00       	mov    ebx,0x899e10
  5079f9:	50                   	push   eax
  5079fa:	e8 71 9f f5 ff       	call   0x461970
  5079ff:	53                   	push   ebx
  507a00:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  507a03:	e8 68 9f f5 ff       	call   0x461970
  507a08:	8b 56 08             	mov    edx,DWORD PTR [esi+0x8]
  507a0b:	52                   	push   edx
  507a0c:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  507a0f:	89 7e 14             	mov    DWORD PTR [esi+0x14],edi
  507a12:	e8 d9 91 f5 ff       	call   0x460bf0
  507a17:	89 46 10             	mov    DWORD PTR [esi+0x10],eax
  507a1a:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  507a1e:	89 46 18             	mov    DWORD PTR [esi+0x18],eax
  507a21:	89 6e 1c             	mov    DWORD PTR [esi+0x1c],ebp
  507a24:	a1 fc 73 91 00       	mov    eax,ds:0x9173fc
  507a29:	89 30                	mov    DWORD PTR [eax],esi
  507a2b:	89 35 fc 73 91 00    	mov    DWORD PTR ds:0x9173fc,esi
  507a31:	83 c4 0c             	add    esp,0xc
  507a34:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  507a37:	c7 06 f8 73 91 00    	mov    DWORD PTR [esi],0x9173f8
  507a3d:	8b ce                	mov    ecx,esi
  507a3f:	eb 02                	jmp    0x507a43
  507a41:	33 c9                	xor    ecx,ecx
  507a43:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  507a47:	3b c5                	cmp    eax,ebp
  507a49:	c7 44 24 28 ff ff ff 	mov    DWORD PTR [esp+0x28],0xffffffff
  507a50:	ff 
  507a51:	89 4f 70             	mov    DWORD PTR [edi+0x70],ecx
  507a54:	74 10                	je     0x507a66
  507a56:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  507a5a:	52                   	push   edx
  507a5b:	8b 54 24 20          	mov    edx,DWORD PTR [esp+0x20]
  507a5f:	52                   	push   edx
  507a60:	50                   	push   eax
  507a61:	e8 2a e6 ff ff       	call   0x506090
  507a66:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  507a6a:	8b c7                	mov    eax,edi
  507a6c:	5f                   	pop    edi
  507a6d:	5e                   	pop    esi
  507a6e:	5d                   	pop    ebp
  507a6f:	5b                   	pop    ebx
  507a70:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  507a77:	83 c4 1c             	add    esp,0x1c
  507a7a:	c3                   	ret
  507a7b:	cc                   	int3
  507a7c:	cc                   	int3
  507a7d:	cc                   	int3
  507a7e:	cc                   	int3
  507a7f:	cc                   	int3
  507a80:	51                   	push   ecx
  507a81:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  507a85:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  507a88:	53                   	push   ebx
  507a89:	55                   	push   ebp
  507a8a:	56                   	push   esi
  507a8b:	8d 4c 01 08          	lea    ecx,[ecx+eax*1+0x8]
  507a8f:	57                   	push   edi
  507a90:	33 ed                	xor    ebp,ebp
  507a92:	8d 70 08             	lea    esi,[eax+0x8]
  507a95:	33 db                	xor    ebx,ebx
  507a97:	33 ff                	xor    edi,edi
  507a99:	3b f1                	cmp    esi,ecx
  507a9b:	89 6c 24 10          	mov    DWORD PTR [esp+0x10],ebp
  507a9f:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  507aa3:	74 5a                	je     0x507aff
  507aa5:	8b 06                	mov    eax,DWORD PTR [esi]
  507aa7:	3d 01 00 31 33       	cmp    eax,0x33310001
  507aac:	75 05                	jne    0x507ab3
  507aae:	8d 5e 08             	lea    ebx,[esi+0x8]
  507ab1:	eb 41                	jmp    0x507af4
  507ab3:	3d 02 00 31 33       	cmp    eax,0x33310002
  507ab8:	74 3a                	je     0x507af4
  507aba:	3d 03 00 31 33       	cmp    eax,0x33310003
  507abf:	74 33                	je     0x507af4
  507ac1:	3d 04 00 31 33       	cmp    eax,0x33310004
  507ac6:	75 1e                	jne    0x507ae6
  507ac8:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  507acb:	b8 85 10 42 08       	mov    eax,0x8421085
  507ad0:	f7 e1                	mul    ecx
  507ad2:	2b ca                	sub    ecx,edx
  507ad4:	d1 e9                	shr    ecx,1
  507ad6:	03 ca                	add    ecx,edx
  507ad8:	c1 e9 06             	shr    ecx,0x6
  507adb:	8b e9                	mov    ebp,ecx
  507add:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  507ae1:	8d 7e 08             	lea    edi,[esi+0x8]
  507ae4:	eb 0e                	jmp    0x507af4
  507ae6:	3d 05 00 31 33       	cmp    eax,0x33310005
  507aeb:	75 07                	jne    0x507af4
  507aed:	8d 56 08             	lea    edx,[esi+0x8]
  507af0:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  507af4:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507af7:	8d 74 06 08          	lea    esi,[esi+eax*1+0x8]
  507afb:	3b f1                	cmp    esi,ecx
  507afd:	75 a6                	jne    0x507aa5
  507aff:	8b 4b 70             	mov    ecx,DWORD PTR [ebx+0x70]
  507b02:	8b 51 1c             	mov    edx,DWORD PTR [ecx+0x1c]
  507b05:	52                   	push   edx
  507b06:	6a 00                	push   0x0
  507b08:	e8 93 53 ff ff       	call   0x4fcea0
  507b0d:	85 ff                	test   edi,edi
  507b0f:	74 0f                	je     0x507b20
  507b11:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  507b15:	8b 4b 70             	mov    ecx,DWORD PTR [ebx+0x70]
  507b18:	55                   	push   ebp
  507b19:	50                   	push   eax
  507b1a:	57                   	push   edi
  507b1b:	e8 c0 e5 ff ff       	call   0x5060e0
  507b20:	8b 73 70             	mov    esi,DWORD PTR [ebx+0x70]
  507b23:	33 ff                	xor    edi,edi
  507b25:	3b f7                	cmp    esi,edi
  507b27:	74 17                	je     0x507b40
  507b29:	8b ce                	mov    ecx,esi
  507b2b:	e8 e0 b1 ff ff       	call   0x502d10
  507b30:	8b 0d 44 60 91 00    	mov    ecx,DWORD PTR ds:0x916044
  507b36:	56                   	push   esi
  507b37:	51                   	push   ecx
  507b38:	e8 63 c1 f5 ff       	call   0x463ca0
  507b3d:	83 c4 08             	add    esp,0x8
  507b40:	89 7b 70             	mov    DWORD PTR [ebx+0x70],edi
  507b43:	5f                   	pop    edi
  507b44:	5e                   	pop    esi
  507b45:	5d                   	pop    ebp
  507b46:	5b                   	pop    ebx
  507b47:	59                   	pop    ecx
  507b48:	c3                   	ret
  507b49:	cc                   	int3
  507b4a:	cc                   	int3
  507b4b:	cc                   	int3
  507b4c:	cc                   	int3
  507b4d:	cc                   	int3
  507b4e:	cc                   	int3
  507b4f:	cc                   	int3
  507b50:	53                   	push   ebx
  507b51:	56                   	push   esi
  507b52:	57                   	push   edi
  507b53:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  507b57:	8b 07                	mov    eax,DWORD PTR [edi]
  507b59:	3d 00 00 30 b3       	cmp    eax,0xb3300000
  507b5e:	0f 85 dd 00 00 00    	jne    0x507c41
  507b64:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  507b67:	8d 77 08             	lea    esi,[edi+0x8]
  507b6a:	8d 7c 39 08          	lea    edi,[ecx+edi*1+0x8]
  507b6e:	33 c0                	xor    eax,eax
  507b70:	3b f7                	cmp    esi,edi
  507b72:	74 6b                	je     0x507bdf
  507b74:	8b 0e                	mov    ecx,DWORD PTR [esi]
  507b76:	81 f9 00 00 31 b3    	cmp    ecx,0xb3310000
  507b7c:	75 14                	jne    0x507b92
  507b7e:	56                   	push   esi
  507b7f:	e8 5c fd ff ff       	call   0x5078e0
  507b84:	8b 50 70             	mov    edx,DWORD PTR [eax+0x70]
  507b87:	83 c4 04             	add    esp,0x4
  507b8a:	89 15 48 60 91 00    	mov    DWORD PTR ds:0x916048,edx
  507b90:	eb 42                	jmp    0x507bd4
  507b92:	81 f9 00 00 32 b3    	cmp    ecx,0xb3320000
  507b98:	75 3a                	jne    0x507bd4
  507b9a:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  507b9d:	8b 54 31 14          	mov    edx,DWORD PTR [ecx+esi*1+0x14]
  507ba1:	8b 5e 20             	mov    ebx,DWORD PTR [esi+0x20]
  507ba4:	85 db                	test   ebx,ebx
  507ba6:	8d 4c 31 10          	lea    ecx,[ecx+esi*1+0x10]
  507baa:	8d 54 0a 08          	lea    edx,[edx+ecx*1+0x8]
  507bae:	8d 4e 10             	lea    ecx,[esi+0x10]
  507bb1:	75 07                	jne    0x507bba
  507bb3:	c7 41 10 01 00 00 00 	mov    DWORD PTR [ecx+0x10],0x1
  507bba:	89 51 14             	mov    DWORD PTR [ecx+0x14],edx
  507bbd:	8b 15 7c c1 91 00    	mov    edx,DWORD PTR ds:0x91c17c
  507bc3:	89 0a                	mov    DWORD PTR [edx],ecx
  507bc5:	89 0d 7c c1 91 00    	mov    DWORD PTR ds:0x91c17c,ecx
  507bcb:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  507bce:	c7 01 78 c1 91 00    	mov    DWORD PTR [ecx],0x91c178
  507bd4:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  507bd7:	8d 74 0e 08          	lea    esi,[esi+ecx*1+0x8]
  507bdb:	3b f7                	cmp    esi,edi
  507bdd:	75 95                	jne    0x507b74
  507bdf:	8b 35 78 c1 91 00    	mov    esi,DWORD PTR ds:0x91c178
  507be5:	81 fe 78 c1 91 00    	cmp    esi,0x91c178
  507beb:	74 4b                	je     0x507c38
  507bed:	8b 48 60             	mov    ecx,DWORD PTR [eax+0x60]
  507bf0:	39 4e 0c             	cmp    DWORD PTR [esi+0xc],ecx
  507bf3:	74 13                	je     0x507c08
  507bf5:	8b 36                	mov    esi,DWORD PTR [esi]
  507bf7:	81 fe 78 c1 91 00    	cmp    esi,0x91c178
  507bfd:	75 f1                	jne    0x507bf0
  507bff:	5f                   	pop    edi
  507c00:	5e                   	pop    esi
  507c01:	b8 01 00 00 00       	mov    eax,0x1
  507c06:	5b                   	pop    ebx
  507c07:	c3                   	ret
  507c08:	8b 78 70             	mov    edi,DWORD PTR [eax+0x70]
  507c0b:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  507c0e:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  507c11:	8d 88 87 00 00 00    	lea    ecx,[eax+0x87]
  507c17:	83 e1 80             	and    ecx,0xffffff80
  507c1a:	2b d1                	sub    edx,ecx
  507c1c:	8d 5c 02 08          	lea    ebx,[edx+eax*1+0x8]
  507c20:	53                   	push   ebx
  507c21:	6a 00                	push   0x0
  507c23:	51                   	push   ecx
  507c24:	8b cf                	mov    ecx,edi
  507c26:	e8 85 51 ff ff       	call   0x4fcdb0
  507c2b:	89 5f 1c             	mov    DWORD PTR [edi+0x1c],ebx
  507c2e:	8b 06                	mov    eax,DWORD PTR [esi]
  507c30:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  507c33:	89 06                	mov    DWORD PTR [esi],eax
  507c35:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  507c38:	5f                   	pop    edi
  507c39:	5e                   	pop    esi
  507c3a:	b8 01 00 00 00       	mov    eax,0x1
  507c3f:	5b                   	pop    ebx
  507c40:	c3                   	ret
  507c41:	3d 00 00 32 b3       	cmp    eax,0xb3320000
  507c46:	75 12                	jne    0x507c5a
  507c48:	57                   	push   edi
  507c49:	e8 f2 af ff ff       	call   0x502c40
  507c4e:	83 c4 04             	add    esp,0x4
  507c51:	5f                   	pop    edi
  507c52:	5e                   	pop    esi
  507c53:	b8 01 00 00 00       	mov    eax,0x1
  507c58:	5b                   	pop    ebx
  507c59:	c3                   	ret
  507c5a:	3d 00 01 30 b0       	cmp    eax,0xb0300100
  507c5f:	0f 85 9b 00 00 00    	jne    0x507d00
  507c65:	8b 47 0c             	mov    eax,DWORD PTR [edi+0xc]
  507c68:	8b 5c 38 14          	mov    ebx,DWORD PTR [eax+edi*1+0x14]
  507c6c:	8d 4c 38 10          	lea    ecx,[eax+edi*1+0x10]
  507c70:	83 7f 10 01          	cmp    DWORD PTR [edi+0x10],0x1
  507c74:	75 77                	jne    0x507ced
  507c76:	8d 54 0b 10          	lea    edx,[ebx+ecx*1+0x10]
  507c7a:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  507c7e:	b8 4f ec c4 4e       	mov    eax,0x4ec4ec4f
  507c83:	f7 e3                	mul    ebx
  507c85:	a1 44 60 91 00       	mov    eax,ds:0x916044
  507c8a:	8b 5c 0b 0c          	mov    ebx,DWORD PTR [ebx+ecx*1+0xc]
  507c8e:	55                   	push   ebp
  507c8f:	8b f2                	mov    esi,edx
  507c91:	50                   	push   eax
  507c92:	8d 69 08             	lea    ebp,[ecx+0x8]
  507c95:	c1 ee 04             	shr    esi,0x4
  507c98:	c1 eb 04             	shr    ebx,0x4
  507c9b:	e8 d0 bf f5 ff       	call   0x463c70
  507ca0:	83 c4 04             	add    esp,0x4
  507ca3:	85 c0                	test   eax,eax
  507ca5:	74 2d                	je     0x507cd4
  507ca7:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  507cab:	8b 15 48 60 91 00    	mov    edx,DWORD PTR ds:0x916048
  507cb1:	53                   	push   ebx
  507cb2:	56                   	push   esi
  507cb3:	51                   	push   ecx
  507cb4:	55                   	push   ebp
  507cb5:	52                   	push   edx
  507cb6:	8b c8                	mov    ecx,eax
  507cb8:	e8 53 b2 ff ff       	call   0x502f10
  507cbd:	8b c8                	mov    ecx,eax
  507cbf:	89 47 14             	mov    DWORD PTR [edi+0x14],eax
  507cc2:	e8 29 b3 ff ff       	call   0x502ff0
  507cc7:	5d                   	pop    ebp
  507cc8:	b8 01 00 00 00       	mov    eax,0x1
  507ccd:	89 47 18             	mov    DWORD PTR [edi+0x18],eax
  507cd0:	5f                   	pop    edi
  507cd1:	5e                   	pop    esi
  507cd2:	5b                   	pop    ebx
  507cd3:	c3                   	ret
  507cd4:	33 c0                	xor    eax,eax
  507cd6:	8b c8                	mov    ecx,eax
  507cd8:	89 47 14             	mov    DWORD PTR [edi+0x14],eax
  507cdb:	e8 10 b3 ff ff       	call   0x502ff0
  507ce0:	5d                   	pop    ebp
  507ce1:	b8 01 00 00 00       	mov    eax,0x1
  507ce6:	89 47 18             	mov    DWORD PTR [edi+0x18],eax
  507ce9:	5f                   	pop    edi
  507cea:	5e                   	pop    esi
  507ceb:	5b                   	pop    ebx
  507cec:	c3                   	ret
  507ced:	b8 01 00 00 00       	mov    eax,0x1
  507cf2:	c7 47 14 00 00 00 00 	mov    DWORD PTR [edi+0x14],0x0
  507cf9:	89 47 18             	mov    DWORD PTR [edi+0x18],eax
  507cfc:	5f                   	pop    edi
  507cfd:	5e                   	pop    esi
  507cfe:	5b                   	pop    ebx
  507cff:	c3                   	ret
  507d00:	5f                   	pop    edi
  507d01:	5e                   	pop    esi
  507d02:	33 c0                	xor    eax,eax
  507d04:	5b                   	pop    ebx
  507d05:	c3                   	ret
  507d06:	cc                   	int3
  507d07:	cc                   	int3
  507d08:	cc                   	int3
  507d09:	cc                   	int3
  507d0a:	cc                   	int3
  507d0b:	cc                   	int3
  507d0c:	cc                   	int3
  507d0d:	cc                   	int3
  507d0e:	cc                   	int3
  507d0f:	cc                   	int3
  507d10:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507d14:	8b 08                	mov    ecx,DWORD PTR [eax]
  507d16:	81 f9 00 00 30 b3    	cmp    ecx,0xb3300000
  507d1c:	56                   	push   esi
  507d1d:	75 3f                	jne    0x507d5e
  507d1f:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  507d22:	57                   	push   edi
  507d23:	8d 70 08             	lea    esi,[eax+0x8]
  507d26:	8d 7c 01 08          	lea    edi,[ecx+eax*1+0x8]
  507d2a:	3b f7                	cmp    esi,edi
  507d2c:	74 28                	je     0x507d56
  507d2e:	8b ff                	mov    edi,edi
  507d30:	81 3e 00 00 31 b3    	cmp    DWORD PTR [esi],0xb3310000
  507d36:	75 13                	jne    0x507d4b
  507d38:	56                   	push   esi
  507d39:	e8 42 fd ff ff       	call   0x507a80
  507d3e:	83 c4 04             	add    esp,0x4
  507d41:	c7 05 48 60 91 00 00 	mov    DWORD PTR ds:0x916048,0x0
  507d48:	00 00 00 
  507d4b:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  507d4e:	8d 74 16 08          	lea    esi,[esi+edx*1+0x8]
  507d52:	3b f7                	cmp    esi,edi
  507d54:	75 da                	jne    0x507d30
  507d56:	5f                   	pop    edi
  507d57:	b8 01 00 00 00       	mov    eax,0x1
  507d5c:	5e                   	pop    esi
  507d5d:	c3                   	ret
  507d5e:	81 f9 00 00 32 b3    	cmp    ecx,0xb3320000
  507d64:	74 2b                	je     0x507d91
  507d66:	81 f9 00 01 30 b0    	cmp    ecx,0xb0300100
  507d6c:	75 2a                	jne    0x507d98
  507d6e:	83 78 10 01          	cmp    DWORD PTR [eax+0x10],0x1
  507d72:	75 1d                	jne    0x507d91
  507d74:	8b 70 14             	mov    esi,DWORD PTR [eax+0x14]
  507d77:	85 f6                	test   esi,esi
  507d79:	74 16                	je     0x507d91
  507d7b:	8b ce                	mov    ecx,esi
  507d7d:	e8 fe b1 ff ff       	call   0x502f80
  507d82:	a1 44 60 91 00       	mov    eax,ds:0x916044
  507d87:	56                   	push   esi
  507d88:	50                   	push   eax
  507d89:	e8 12 bf f5 ff       	call   0x463ca0
  507d8e:	83 c4 08             	add    esp,0x8
  507d91:	b8 01 00 00 00       	mov    eax,0x1
  507d96:	5e                   	pop    esi
  507d97:	c3                   	ret
  507d98:	33 c0                	xor    eax,eax
  507d9a:	5e                   	pop    esi
  507d9b:	c3                   	ret
  507d9c:	cc                   	int3
  507d9d:	cc                   	int3
  507d9e:	cc                   	int3
  507d9f:	cc                   	int3
  507da0:	56                   	push   esi
  507da1:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  507da5:	8b 06                	mov    eax,DWORD PTR [esi]
  507da7:	85 c0                	test   eax,eax
  507da9:	74 09                	je     0x507db4
  507dab:	50                   	push   eax
  507dac:	e8 4f ad 14 00       	call   0x652b00
  507db1:	83 c4 04             	add    esp,0x4
  507db4:	56                   	push   esi
  507db5:	e8 46 ad 14 00       	call   0x652b00
  507dba:	83 c4 04             	add    esp,0x4
  507dbd:	5e                   	pop    esi
  507dbe:	c3                   	ret
  507dbf:	cc                   	int3
  507dc0:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  507dc4:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  507dc8:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  507dcc:	50                   	push   eax
  507dcd:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  507dd1:	51                   	push   ecx
  507dd2:	52                   	push   edx
  507dd3:	50                   	push   eax
  507dd4:	b9 98 a0 91 00       	mov    ecx,0x91a098
  507dd9:	e8 52 eb ff ff       	call   0x506930
  507dde:	f7 d8                	neg    eax
  507de0:	1b c0                	sbb    eax,eax
  507de2:	f7 d8                	neg    eax
  507de4:	c3                   	ret
  507de5:	cc                   	int3
  507de6:	cc                   	int3
  507de7:	cc                   	int3
  507de8:	cc                   	int3
  507de9:	cc                   	int3
  507dea:	cc                   	int3
  507deb:	cc                   	int3
  507dec:	cc                   	int3
  507ded:	cc                   	int3
  507dee:	cc                   	int3
  507def:	cc                   	int3
  507df0:	56                   	push   esi
  507df1:	57                   	push   edi
  507df2:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  507df6:	8b 47 08             	mov    eax,DWORD PTR [edi+0x8]
  507df9:	85 c0                	test   eax,eax
  507dfb:	8b 77 04             	mov    esi,DWORD PTR [edi+0x4]
  507dfe:	75 09                	jne    0x507e09
  507e00:	56                   	push   esi
  507e01:	e8 7a 2b 14 00       	call   0x64a980
  507e06:	83 c4 04             	add    esp,0x4
  507e09:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  507e0c:	8d 4c 30 08          	lea    ecx,[eax+esi*1+0x8]
  507e10:	51                   	push   ecx
  507e11:	8d 56 08             	lea    edx,[esi+0x8]
  507e14:	52                   	push   edx
  507e15:	e8 76 2b 14 00       	call   0x64a990
  507e1a:	56                   	push   esi
  507e1b:	e8 c0 fa ff ff       	call   0x5078e0
  507e20:	8b 48 78             	mov    ecx,DWORD PTR [eax+0x78]
  507e23:	89 4f 10             	mov    DWORD PTR [edi+0x10],ecx
  507e26:	8b 50 70             	mov    edx,DWORD PTR [eax+0x70]
  507e29:	8b 4a 18             	mov    ecx,DWORD PTR [edx+0x18]
  507e2c:	83 c4 0c             	add    esp,0xc
  507e2f:	89 4f 14             	mov    DWORD PTR [edi+0x14],ecx
  507e32:	89 47 1c             	mov    DWORD PTR [edi+0x1c],eax
  507e35:	5f                   	pop    edi
  507e36:	5e                   	pop    esi
  507e37:	c3                   	ret
  507e38:	cc                   	int3
  507e39:	cc                   	int3
  507e3a:	cc                   	int3
  507e3b:	cc                   	int3
  507e3c:	cc                   	int3
  507e3d:	cc                   	int3
  507e3e:	cc                   	int3
  507e3f:	cc                   	int3
  507e40:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507e44:	50                   	push   eax
  507e45:	b9 98 a0 91 00       	mov    ecx,0x91a098
  507e4a:	e8 11 ec ff ff       	call   0x506a60
  507e4f:	c3                   	ret
  507e50:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507e54:	8b 48 1c             	mov    ecx,DWORD PTR [eax+0x1c]
  507e57:	89 4c 24 04          	mov    DWORD PTR [esp+0x4],ecx
  507e5b:	e9 20 fc ff ff       	jmp    0x507a80
  507e60:	56                   	push   esi
  507e61:	8b f1                	mov    esi,ecx
  507e63:	8b 06                	mov    eax,DWORD PTR [esi]
  507e65:	3b c6                	cmp    eax,esi
  507e67:	74 20                	je     0x507e89
  507e69:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  507e70:	8b 08                	mov    ecx,DWORD PTR [eax]
  507e72:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  507e75:	89 0a                	mov    DWORD PTR [edx],ecx
  507e77:	50                   	push   eax
  507e78:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  507e7b:	e8 c0 e5 f5 ff       	call   0x466440
  507e80:	8b 06                	mov    eax,DWORD PTR [esi]
  507e82:	83 c4 04             	add    esp,0x4
  507e85:	3b c6                	cmp    eax,esi
  507e87:	75 e7                	jne    0x507e70
  507e89:	5e                   	pop    esi
  507e8a:	c3                   	ret
  507e8b:	cc                   	int3
  507e8c:	cc                   	int3
  507e8d:	cc                   	int3
  507e8e:	cc                   	int3
  507e8f:	cc                   	int3
  507e90:	6a ff                	push   0xffffffff
  507e92:	68 ae de 86 00       	push   0x86deae
  507e97:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  507e9d:	50                   	push   eax
  507e9e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  507ea5:	51                   	push   ecx
  507ea6:	56                   	push   esi
  507ea7:	8b f1                	mov    esi,ecx
  507ea9:	57                   	push   edi
  507eaa:	89 74 24 08          	mov    DWORD PTR [esp+0x8],esi
  507eae:	8d be 80 00 00 00    	lea    edi,[esi+0x80]
  507eb4:	8b cf                	mov    ecx,edi
  507eb6:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  507ebd:	00 
  507ebe:	e8 bd e5 ff ff       	call   0x506480
  507ec3:	8b 86 88 00 00 00    	mov    eax,DWORD PTR [esi+0x88]
  507ec9:	85 c0                	test   eax,eax
  507ecb:	74 27                	je     0x507ef4
  507ecd:	8b 08                	mov    ecx,DWORD PTR [eax]
  507ecf:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  507ed2:	89 08                	mov    DWORD PTR [eax],ecx
  507ed4:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  507ed7:	8b 86 88 00 00 00    	mov    eax,DWORD PTR [esi+0x88]
  507edd:	85 c0                	test   eax,eax
  507edf:	74 09                	je     0x507eea
  507ee1:	50                   	push   eax
  507ee2:	e8 59 e5 f5 ff       	call   0x466440
  507ee7:	83 c4 04             	add    esp,0x4
  507eea:	c7 86 88 00 00 00 00 	mov    DWORD PTR [esi+0x88],0x0
  507ef1:	00 00 00 
  507ef4:	8b cf                	mov    ecx,edi
  507ef6:	c7 44 24 14 ff ff ff 	mov    DWORD PTR [esp+0x14],0xffffffff
  507efd:	ff 
  507efe:	e8 3d e5 ff ff       	call   0x506440
  507f03:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  507f07:	5f                   	pop    edi
  507f08:	5e                   	pop    esi
  507f09:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  507f10:	83 c4 10             	add    esp,0x10
  507f13:	c3                   	ret
  507f14:	cc                   	int3
  507f15:	cc                   	int3
  507f16:	cc                   	int3
  507f17:	cc                   	int3
  507f18:	cc                   	int3
  507f19:	cc                   	int3
  507f1a:	cc                   	int3
  507f1b:	cc                   	int3
  507f1c:	cc                   	int3
  507f1d:	cc                   	int3
  507f1e:	cc                   	int3
  507f1f:	cc                   	int3
  507f20:	56                   	push   esi
  507f21:	8b f1                	mov    esi,ecx
  507f23:	e8 68 ff ff ff       	call   0x507e90
  507f28:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  507f2d:	74 0f                	je     0x507f3e
  507f2f:	a1 64 60 91 00       	mov    eax,ds:0x916064
  507f34:	56                   	push   esi
  507f35:	50                   	push   eax
  507f36:	e8 65 bd f5 ff       	call   0x463ca0
  507f3b:	83 c4 08             	add    esp,0x8
  507f3e:	8b c6                	mov    eax,esi
  507f40:	5e                   	pop    esi
  507f41:	c2 04 00             	ret    0x4
  507f44:	cc                   	int3
  507f45:	cc                   	int3
  507f46:	cc                   	int3
  507f47:	cc                   	int3
  507f48:	cc                   	int3
  507f49:	cc                   	int3
  507f4a:	cc                   	int3
  507f4b:	cc                   	int3
  507f4c:	cc                   	int3
  507f4d:	cc                   	int3
  507f4e:	cc                   	int3
  507f4f:	cc                   	int3
  507f50:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  507f54:	0f b7 50 1e          	movzx  edx,WORD PTR [eax+0x1e]
  507f58:	ff 4c 91 04          	dec    DWORD PTR [ecx+edx*4+0x4]
  507f5c:	ff 09                	dec    DWORD PTR [ecx]
  507f5e:	66 ff 48 1c          	dec    WORD PTR [eax+0x1c]
  507f62:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  507f66:	8b 08                	mov    ecx,DWORD PTR [eax]
  507f68:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  507f6b:	89 0a                	mov    DWORD PTR [edx],ecx
  507f6d:	50                   	push   eax
  507f6e:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  507f71:	a1 60 60 91 00       	mov    eax,ds:0x916060
  507f76:	50                   	push   eax
  507f77:	e8 24 bd f5 ff       	call   0x463ca0
  507f7c:	83 c4 08             	add    esp,0x8
  507f7f:	c2 08 00             	ret    0x8
  507f82:	cc                   	int3
  507f83:	cc                   	int3
  507f84:	cc                   	int3
  507f85:	cc                   	int3
  507f86:	cc                   	int3
  507f87:	cc                   	int3
  507f88:	cc                   	int3
  507f89:	cc                   	int3
  507f8a:	cc                   	int3
  507f8b:	cc                   	int3
  507f8c:	cc                   	int3
  507f8d:	cc                   	int3
  507f8e:	cc                   	int3
  507f8f:	cc                   	int3
  507f90:	8b c1                	mov    eax,ecx
  507f92:	89 00                	mov    DWORD PTR [eax],eax
  507f94:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  507f97:	c3                   	ret
  507f98:	cc                   	int3
  507f99:	cc                   	int3
  507f9a:	cc                   	int3
  507f9b:	cc                   	int3
  507f9c:	cc                   	int3
  507f9d:	cc                   	int3
  507f9e:	cc                   	int3
  507f9f:	cc                   	int3
  507fa0:	51                   	push   ecx
  507fa1:	57                   	push   edi
  507fa2:	8b f9                	mov    edi,ecx
  507fa4:	8b 87 78 03 00 00    	mov    eax,DWORD PTR [edi+0x378]
  507faa:	8d 8f 78 03 00 00    	lea    ecx,[edi+0x378]
  507fb0:	3b c1                	cmp    eax,ecx
  507fb2:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  507fb6:	0f 84 93 00 00 00    	je     0x50804f
  507fbc:	53                   	push   ebx
  507fbd:	55                   	push   ebp
  507fbe:	56                   	push   esi
  507fbf:	eb 04                	jmp    0x507fc5
  507fc1:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  507fc5:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  507fc9:	85 48 18             	test   DWORD PTR [eax+0x18],ecx
  507fcc:	76 6a                	jbe    0x508038
  507fce:	8b 70 08             	mov    esi,DWORD PTR [eax+0x8]
  507fd1:	8d 68 08             	lea    ebp,[eax+0x8]
  507fd4:	3b f5                	cmp    esi,ebp
  507fd6:	74 60                	je     0x508038
  507fd8:	eb 06                	jmp    0x507fe0
  507fda:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  507fe0:	8b 8e 80 00 00 00    	mov    ecx,DWORD PTR [esi+0x80]
  507fe6:	8d 9e 80 00 00 00    	lea    ebx,[esi+0x80]
  507fec:	3b cb                	cmp    ecx,ebx
  507fee:	74 42                	je     0x508032
  507ff0:	8b 86 84 00 00 00    	mov    eax,DWORD PTR [esi+0x84]
  507ff6:	8b 08                	mov    ecx,DWORD PTR [eax]
  507ff8:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  507ffb:	89 0a                	mov    DWORD PTR [edx],ecx
  507ffd:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  508000:	0f b7 4e 1e          	movzx  ecx,WORD PTR [esi+0x1e]
  508004:	ff 4c 8f 04          	dec    DWORD PTR [edi+ecx*4+0x4]
  508008:	ff 0f                	dec    DWORD PTR [edi]
  50800a:	66 ff 4e 1c          	dec    WORD PTR [esi+0x1c]
  50800e:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508011:	8b 08                	mov    ecx,DWORD PTR [eax]
  508013:	89 0a                	mov    DWORD PTR [edx],ecx
  508015:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  508018:	8b 15 60 60 91 00    	mov    edx,DWORD PTR ds:0x916060
  50801e:	50                   	push   eax
  50801f:	52                   	push   edx
  508020:	e8 7b bc f5 ff       	call   0x463ca0
  508025:	8b 03                	mov    eax,DWORD PTR [ebx]
  508027:	83 c4 08             	add    esp,0x8
  50802a:	3b c3                	cmp    eax,ebx
  50802c:	75 c2                	jne    0x507ff0
  50802e:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  508032:	8b 36                	mov    esi,DWORD PTR [esi]
  508034:	3b f5                	cmp    esi,ebp
  508036:	75 a8                	jne    0x507fe0
  508038:	8b 00                	mov    eax,DWORD PTR [eax]
  50803a:	8d 8f 78 03 00 00    	lea    ecx,[edi+0x378]
  508040:	3b c1                	cmp    eax,ecx
  508042:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  508046:	0f 85 75 ff ff ff    	jne    0x507fc1
  50804c:	5e                   	pop    esi
  50804d:	5d                   	pop    ebp
  50804e:	5b                   	pop    ebx
  50804f:	5f                   	pop    edi
  508050:	59                   	pop    ecx
  508051:	c2 04 00             	ret    0x4
  508054:	cc                   	int3
  508055:	cc                   	int3
  508056:	cc                   	int3
  508057:	cc                   	int3
  508058:	cc                   	int3
  508059:	cc                   	int3
  50805a:	cc                   	int3
  50805b:	cc                   	int3
  50805c:	cc                   	int3
  50805d:	cc                   	int3
  50805e:	cc                   	int3
  50805f:	cc                   	int3
  508060:	53                   	push   ebx
  508061:	57                   	push   edi
  508062:	8b f9                	mov    edi,ecx
  508064:	8b 47 08             	mov    eax,DWORD PTR [edi+0x8]
  508067:	8d 5f 08             	lea    ebx,[edi+0x8]
  50806a:	3b c3                	cmp    eax,ebx
  50806c:	74 3b                	je     0x5080a9
  50806e:	56                   	push   esi
  50806f:	90                   	nop
  508070:	8b 77 0c             	mov    esi,DWORD PTR [edi+0xc]
  508073:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  508076:	8b 06                	mov    eax,DWORD PTR [esi]
  508078:	89 01                	mov    DWORD PTR [ecx],eax
  50807a:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50807d:	66 ff 4f 1c          	dec    WORD PTR [edi+0x1c]
  508081:	8b ce                	mov    ecx,esi
  508083:	e8 08 fe ff ff       	call   0x507e90
  508088:	a1 64 60 91 00       	mov    eax,ds:0x916064
  50808d:	56                   	push   esi
  50808e:	50                   	push   eax
  50808f:	e8 0c bc f5 ff       	call   0x463ca0
  508094:	8b 0d 54 6a 91 00    	mov    ecx,DWORD PTR ds:0x916a54
  50809a:	83 c4 08             	add    esp,0x8
  50809d:	49                   	dec    ecx
  50809e:	89 0d 54 6a 91 00    	mov    DWORD PTR ds:0x916a54,ecx
  5080a4:	39 1b                	cmp    DWORD PTR [ebx],ebx
  5080a6:	75 c8                	jne    0x508070
  5080a8:	5e                   	pop    esi
  5080a9:	5f                   	pop    edi
  5080aa:	5b                   	pop    ebx
  5080ab:	c3                   	ret
  5080ac:	cc                   	int3
  5080ad:	cc                   	int3
  5080ae:	cc                   	int3
  5080af:	cc                   	int3
  5080b0:	56                   	push   esi
  5080b1:	57                   	push   edi
  5080b2:	8b f9                	mov    edi,ecx
  5080b4:	8b 37                	mov    esi,DWORD PTR [edi]
  5080b6:	3b f7                	cmp    esi,edi
  5080b8:	74 2c                	je     0x5080e6
  5080ba:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5080c0:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  5080c3:	8b 06                	mov    eax,DWORD PTR [esi]
  5080c5:	89 01                	mov    DWORD PTR [ecx],eax
  5080c7:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5080ca:	8b ce                	mov    ecx,esi
  5080cc:	e8 5f 8c f0 ff       	call   0x410d30
  5080d1:	a1 b4 5f 91 00       	mov    eax,ds:0x915fb4
  5080d6:	56                   	push   esi
  5080d7:	50                   	push   eax
  5080d8:	e8 c3 bb f5 ff       	call   0x463ca0
  5080dd:	8b 37                	mov    esi,DWORD PTR [edi]
  5080df:	83 c4 08             	add    esp,0x8
  5080e2:	3b f7                	cmp    esi,edi
  5080e4:	75 da                	jne    0x5080c0
  5080e6:	5f                   	pop    edi
  5080e7:	5e                   	pop    esi
  5080e8:	c3                   	ret
  5080e9:	cc                   	int3
  5080ea:	cc                   	int3
  5080eb:	cc                   	int3
  5080ec:	cc                   	int3
  5080ed:	cc                   	int3
  5080ee:	cc                   	int3
  5080ef:	cc                   	int3
  5080f0:	56                   	push   esi
  5080f1:	8b f1                	mov    esi,ecx
  5080f3:	8b 06                	mov    eax,DWORD PTR [esi]
  5080f5:	3b c6                	cmp    eax,esi
  5080f7:	74 20                	je     0x508119
  5080f9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  508100:	8b 08                	mov    ecx,DWORD PTR [eax]
  508102:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508105:	89 0a                	mov    DWORD PTR [edx],ecx
  508107:	50                   	push   eax
  508108:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50810b:	e8 f0 a9 14 00       	call   0x652b00
  508110:	8b 06                	mov    eax,DWORD PTR [esi]
  508112:	83 c4 04             	add    esp,0x4
  508115:	3b c6                	cmp    eax,esi
  508117:	75 e7                	jne    0x508100
  508119:	5e                   	pop    esi
  50811a:	c3                   	ret
  50811b:	cc                   	int3
  50811c:	cc                   	int3
  50811d:	cc                   	int3
  50811e:	cc                   	int3
  50811f:	cc                   	int3
  508120:	56                   	push   esi
  508121:	8b f1                	mov    esi,ecx
  508123:	8b 06                	mov    eax,DWORD PTR [esi]
  508125:	3b c6                	cmp    eax,esi
  508127:	74 20                	je     0x508149
  508129:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  508130:	8b 08                	mov    ecx,DWORD PTR [eax]
  508132:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508135:	89 0a                	mov    DWORD PTR [edx],ecx
  508137:	50                   	push   eax
  508138:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50813b:	e8 c0 a9 14 00       	call   0x652b00
  508140:	8b 06                	mov    eax,DWORD PTR [esi]
  508142:	83 c4 04             	add    esp,0x4
  508145:	3b c6                	cmp    eax,esi
  508147:	75 e7                	jne    0x508130
  508149:	5e                   	pop    esi
  50814a:	c3                   	ret
  50814b:	cc                   	int3
  50814c:	cc                   	int3
  50814d:	cc                   	int3
  50814e:	cc                   	int3
  50814f:	cc                   	int3
  508150:	56                   	push   esi
  508151:	8b f1                	mov    esi,ecx
  508153:	8b 06                	mov    eax,DWORD PTR [esi]
  508155:	3b c6                	cmp    eax,esi
  508157:	74 20                	je     0x508179
  508159:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  508160:	8b 08                	mov    ecx,DWORD PTR [eax]
  508162:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508165:	89 0a                	mov    DWORD PTR [edx],ecx
  508167:	50                   	push   eax
  508168:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50816b:	e8 90 a9 14 00       	call   0x652b00
  508170:	8b 06                	mov    eax,DWORD PTR [esi]
  508172:	83 c4 04             	add    esp,0x4
  508175:	3b c6                	cmp    eax,esi
  508177:	75 e7                	jne    0x508160
  508179:	5e                   	pop    esi
  50817a:	c3                   	ret
  50817b:	cc                   	int3
  50817c:	cc                   	int3
  50817d:	cc                   	int3
  50817e:	cc                   	int3
  50817f:	cc                   	int3
  508180:	56                   	push   esi
  508181:	8b f1                	mov    esi,ecx
  508183:	8b 06                	mov    eax,DWORD PTR [esi]
  508185:	3b c6                	cmp    eax,esi
  508187:	74 20                	je     0x5081a9
  508189:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  508190:	8b 08                	mov    ecx,DWORD PTR [eax]
  508192:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508195:	89 0a                	mov    DWORD PTR [edx],ecx
  508197:	50                   	push   eax
  508198:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50819b:	e8 60 a9 14 00       	call   0x652b00
  5081a0:	8b 06                	mov    eax,DWORD PTR [esi]
  5081a2:	83 c4 04             	add    esp,0x4
  5081a5:	3b c6                	cmp    eax,esi
  5081a7:	75 e7                	jne    0x508190
  5081a9:	5e                   	pop    esi
  5081aa:	c3                   	ret
  5081ab:	cc                   	int3
  5081ac:	cc                   	int3
  5081ad:	cc                   	int3
  5081ae:	cc                   	int3
  5081af:	cc                   	int3
  5081b0:	56                   	push   esi
  5081b1:	57                   	push   edi
  5081b2:	8b f9                	mov    edi,ecx
  5081b4:	8b 37                	mov    esi,DWORD PTR [edi]
  5081b6:	3b f7                	cmp    esi,edi
  5081b8:	74 2c                	je     0x5081e6
  5081ba:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5081c0:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  5081c3:	8b 06                	mov    eax,DWORD PTR [esi]
  5081c5:	89 01                	mov    DWORD PTR [ecx],eax
  5081c7:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5081ca:	8b ce                	mov    ecx,esi
  5081cc:	e8 bf fc ff ff       	call   0x507e90
  5081d1:	a1 64 60 91 00       	mov    eax,ds:0x916064
  5081d6:	56                   	push   esi
  5081d7:	50                   	push   eax
  5081d8:	e8 c3 ba f5 ff       	call   0x463ca0
  5081dd:	8b 37                	mov    esi,DWORD PTR [edi]
  5081df:	83 c4 08             	add    esp,0x8
  5081e2:	3b f7                	cmp    esi,edi
  5081e4:	75 da                	jne    0x5081c0
  5081e6:	5f                   	pop    edi
  5081e7:	5e                   	pop    esi
  5081e8:	c3                   	ret
  5081e9:	cc                   	int3
  5081ea:	cc                   	int3
  5081eb:	cc                   	int3
  5081ec:	cc                   	int3
  5081ed:	cc                   	int3
  5081ee:	cc                   	int3
  5081ef:	cc                   	int3
  5081f0:	51                   	push   ecx
  5081f1:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  5081f4:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  5081f7:	53                   	push   ebx
  5081f8:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  5081fb:	84 db                	test   bl,bl
  5081fd:	56                   	push   esi
  5081fe:	57                   	push   edi
  5081ff:	8b 7c 24 18          	mov    edi,DWORD PTR [esp+0x18]
  508203:	75 17                	jne    0x50821c
  508205:	8b 37                	mov    esi,DWORD PTR [edi]
  508207:	39 70 0c             	cmp    DWORD PTR [eax+0xc],esi
  50820a:	73 05                	jae    0x508211
  50820c:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50820f:	eb 04                	jmp    0x508215
  508211:	8b d0                	mov    edx,eax
  508213:	8b 00                	mov    eax,DWORD PTR [eax]
  508215:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  508218:	84 db                	test   bl,bl
  50821a:	74 eb                	je     0x508207
  50821c:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  50821f:	3b d0                	cmp    edx,eax
  508221:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  508225:	74 1a                	je     0x508241
  508227:	8b 0f                	mov    ecx,DWORD PTR [edi]
  508229:	3b 4a 0c             	cmp    ecx,DWORD PTR [edx+0xc]
  50822c:	72 13                	jb     0x508241
  50822e:	8d 44 24 18          	lea    eax,[esp+0x18]
  508232:	8b 10                	mov    edx,DWORD PTR [eax]
  508234:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  508238:	5f                   	pop    edi
  508239:	5e                   	pop    esi
  50823a:	89 10                	mov    DWORD PTR [eax],edx
  50823c:	5b                   	pop    ebx
  50823d:	59                   	pop    ecx
  50823e:	c2 08 00             	ret    0x8
  508241:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  508245:	8d 44 24 0c          	lea    eax,[esp+0xc]
  508249:	8b 10                	mov    edx,DWORD PTR [eax]
  50824b:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50824f:	5f                   	pop    edi
  508250:	5e                   	pop    esi
  508251:	89 10                	mov    DWORD PTR [eax],edx
  508253:	5b                   	pop    ebx
  508254:	59                   	pop    ecx
  508255:	c2 08 00             	ret    0x8
  508258:	cc                   	int3
  508259:	cc                   	int3
  50825a:	cc                   	int3
  50825b:	cc                   	int3
  50825c:	cc                   	int3
  50825d:	cc                   	int3
  50825e:	cc                   	int3
  50825f:	cc                   	int3
  508260:	51                   	push   ecx
  508261:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  508264:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  508267:	53                   	push   ebx
  508268:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50826b:	84 db                	test   bl,bl
  50826d:	56                   	push   esi
  50826e:	57                   	push   edi
  50826f:	8b 7c 24 18          	mov    edi,DWORD PTR [esp+0x18]
  508273:	75 17                	jne    0x50828c
  508275:	8b 37                	mov    esi,DWORD PTR [edi]
  508277:	39 70 0c             	cmp    DWORD PTR [eax+0xc],esi
  50827a:	73 05                	jae    0x508281
  50827c:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50827f:	eb 04                	jmp    0x508285
  508281:	8b d0                	mov    edx,eax
  508283:	8b 00                	mov    eax,DWORD PTR [eax]
  508285:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  508288:	84 db                	test   bl,bl
  50828a:	74 eb                	je     0x508277
  50828c:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  50828f:	3b d0                	cmp    edx,eax
  508291:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  508295:	74 1a                	je     0x5082b1
  508297:	8b 0f                	mov    ecx,DWORD PTR [edi]
  508299:	3b 4a 0c             	cmp    ecx,DWORD PTR [edx+0xc]
  50829c:	72 13                	jb     0x5082b1
  50829e:	8d 44 24 18          	lea    eax,[esp+0x18]
  5082a2:	8b 10                	mov    edx,DWORD PTR [eax]
  5082a4:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5082a8:	5f                   	pop    edi
  5082a9:	5e                   	pop    esi
  5082aa:	89 10                	mov    DWORD PTR [eax],edx
  5082ac:	5b                   	pop    ebx
  5082ad:	59                   	pop    ecx
  5082ae:	c2 08 00             	ret    0x8
  5082b1:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  5082b5:	8d 44 24 0c          	lea    eax,[esp+0xc]
  5082b9:	8b 10                	mov    edx,DWORD PTR [eax]
  5082bb:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5082bf:	5f                   	pop    edi
  5082c0:	5e                   	pop    esi
  5082c1:	89 10                	mov    DWORD PTR [eax],edx
  5082c3:	5b                   	pop    ebx
  5082c4:	59                   	pop    ecx
  5082c5:	c2 08 00             	ret    0x8
  5082c8:	cc                   	int3
  5082c9:	cc                   	int3
  5082ca:	cc                   	int3
  5082cb:	cc                   	int3
  5082cc:	cc                   	int3
  5082cd:	cc                   	int3
  5082ce:	cc                   	int3
  5082cf:	cc                   	int3
  5082d0:	56                   	push   esi
  5082d1:	8b f1                	mov    esi,ecx
  5082d3:	e8 88 f4 ff ff       	call   0x507760
  5082d8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  5082dd:	74 09                	je     0x5082e8
  5082df:	56                   	push   esi
  5082e0:	e8 1b a8 14 00       	call   0x652b00
  5082e5:	83 c4 04             	add    esp,0x4
  5082e8:	8b c6                	mov    eax,esi
  5082ea:	5e                   	pop    esi
  5082eb:	c2 04 00             	ret    0x4
  5082ee:	cc                   	int3
  5082ef:	cc                   	int3
  5082f0:	c3                   	ret
  5082f1:	cc                   	int3
  5082f2:	cc                   	int3
  5082f3:	cc                   	int3
  5082f4:	cc                   	int3
  5082f5:	cc                   	int3
  5082f6:	cc                   	int3
  5082f7:	cc                   	int3
  5082f8:	cc                   	int3
  5082f9:	cc                   	int3
  5082fa:	cc                   	int3
  5082fb:	cc                   	int3
  5082fc:	cc                   	int3
  5082fd:	cc                   	int3
  5082fe:	cc                   	int3
  5082ff:	cc                   	int3
  508300:	c3                   	ret
  508301:	cc                   	int3
  508302:	cc                   	int3
  508303:	cc                   	int3
  508304:	cc                   	int3
  508305:	cc                   	int3
  508306:	cc                   	int3
  508307:	cc                   	int3
  508308:	cc                   	int3
  508309:	cc                   	int3
  50830a:	cc                   	int3
  50830b:	cc                   	int3
  50830c:	cc                   	int3
  50830d:	cc                   	int3
  50830e:	cc                   	int3
  50830f:	cc                   	int3
  508310:	6a ff                	push   0xffffffff
  508312:	68 ce de 86 00       	push   0x86dece
  508317:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50831d:	50                   	push   eax
  50831e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  508325:	51                   	push   ecx
  508326:	56                   	push   esi
  508327:	57                   	push   edi
  508328:	8b f9                	mov    edi,ecx
  50832a:	89 7c 24 08          	mov    DWORD PTR [esp+0x8],edi
  50832e:	8b 87 88 00 00 00    	mov    eax,DWORD PTR [edi+0x88]
  508334:	8d b7 88 00 00 00    	lea    esi,[edi+0x88]
  50833a:	3b c6                	cmp    eax,esi
  50833c:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  508343:	00 
  508344:	74 19                	je     0x50835f
  508346:	8b 08                	mov    ecx,DWORD PTR [eax]
  508348:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50834b:	89 0a                	mov    DWORD PTR [edx],ecx
  50834d:	50                   	push   eax
  50834e:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  508351:	e8 ea e0 f5 ff       	call   0x466440
  508356:	8b 06                	mov    eax,DWORD PTR [esi]
  508358:	83 c4 04             	add    esp,0x4
  50835b:	3b c6                	cmp    eax,esi
  50835d:	75 e7                	jne    0x508346
  50835f:	8b 87 80 00 00 00    	mov    eax,DWORD PTR [edi+0x80]
  508365:	8d b7 80 00 00 00    	lea    esi,[edi+0x80]
  50836b:	3b c6                	cmp    eax,esi
  50836d:	c7 44 24 14 ff ff ff 	mov    DWORD PTR [esp+0x14],0xffffffff
  508374:	ff 
  508375:	74 19                	je     0x508390
  508377:	8b 08                	mov    ecx,DWORD PTR [eax]
  508379:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50837c:	89 0a                	mov    DWORD PTR [edx],ecx
  50837e:	50                   	push   eax
  50837f:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  508382:	e8 b9 e0 f5 ff       	call   0x466440
  508387:	8b 06                	mov    eax,DWORD PTR [esi]
  508389:	83 c4 04             	add    esp,0x4
  50838c:	3b c6                	cmp    eax,esi
  50838e:	75 e7                	jne    0x508377
  508390:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  508394:	5f                   	pop    edi
  508395:	5e                   	pop    esi
  508396:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50839d:	83 c4 10             	add    esp,0x10
  5083a0:	c3                   	ret
  5083a1:	cc                   	int3
  5083a2:	cc                   	int3
  5083a3:	cc                   	int3
  5083a4:	cc                   	int3
  5083a5:	cc                   	int3
  5083a6:	cc                   	int3
  5083a7:	cc                   	int3
  5083a8:	cc                   	int3
  5083a9:	cc                   	int3
  5083aa:	cc                   	int3
  5083ab:	cc                   	int3
  5083ac:	cc                   	int3
  5083ad:	cc                   	int3
  5083ae:	cc                   	int3
  5083af:	cc                   	int3
  5083b0:	81 c1 88 00 00 00    	add    ecx,0x88
  5083b6:	e9 f5 fc ff ff       	jmp    0x5080b0
  5083bb:	cc                   	int3
  5083bc:	cc                   	int3
  5083bd:	cc                   	int3
  5083be:	cc                   	int3
  5083bf:	cc                   	int3
  5083c0:	8b 41 2c             	mov    eax,DWORD PTR [ecx+0x2c]
  5083c3:	56                   	push   esi
  5083c4:	8d 71 2c             	lea    esi,[ecx+0x2c]
  5083c7:	3b c6                	cmp    eax,esi
  5083c9:	74 1e                	je     0x5083e9
  5083cb:	eb 03                	jmp    0x5083d0
  5083cd:	8d 49 00             	lea    ecx,[ecx+0x0]
  5083d0:	8b 08                	mov    ecx,DWORD PTR [eax]
  5083d2:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  5083d5:	89 0a                	mov    DWORD PTR [edx],ecx
  5083d7:	50                   	push   eax
  5083d8:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5083db:	e8 20 a7 14 00       	call   0x652b00
  5083e0:	8b 06                	mov    eax,DWORD PTR [esi]
  5083e2:	83 c4 04             	add    esp,0x4
  5083e5:	3b c6                	cmp    eax,esi
  5083e7:	75 e7                	jne    0x5083d0
  5083e9:	5e                   	pop    esi
  5083ea:	c3                   	ret
  5083eb:	cc                   	int3
  5083ec:	cc                   	int3
  5083ed:	cc                   	int3
  5083ee:	cc                   	int3
  5083ef:	cc                   	int3
  5083f0:	c2 08 00             	ret    0x8
  5083f3:	cc                   	int3
  5083f4:	cc                   	int3
  5083f5:	cc                   	int3
  5083f6:	cc                   	int3
  5083f7:	cc                   	int3
  5083f8:	cc                   	int3
  5083f9:	cc                   	int3
  5083fa:	cc                   	int3
  5083fb:	cc                   	int3
  5083fc:	cc                   	int3
  5083fd:	cc                   	int3
  5083fe:	cc                   	int3
  5083ff:	cc                   	int3
  508400:	56                   	push   esi
  508401:	8b f1                	mov    esi,ecx
  508403:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  508406:	85 c0                	test   eax,eax
  508408:	74 19                	je     0x508423
  50840a:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  50840d:	2b c8                	sub    ecx,eax
  50840f:	c1 f9 03             	sar    ecx,0x3
  508412:	6a 00                	push   0x0
  508414:	c1 e1 03             	shl    ecx,0x3
  508417:	51                   	push   ecx
  508418:	50                   	push   eax
  508419:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50841e:	e8 4d 7f 0c 00       	call   0x5d0370
  508423:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  50842a:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  508431:	c7 46 0c 00 00 00 00 	mov    DWORD PTR [esi+0xc],0x0
  508438:	5e                   	pop    esi
  508439:	c3                   	ret
  50843a:	cc                   	int3
  50843b:	cc                   	int3
  50843c:	cc                   	int3
  50843d:	cc                   	int3
  50843e:	cc                   	int3
  50843f:	cc                   	int3
  508440:	56                   	push   esi
  508441:	8b f1                	mov    esi,ecx
  508443:	e8 48 c5 ff ff       	call   0x504990
  508448:	8b c6                	mov    eax,esi
  50844a:	5e                   	pop    esi
  50844b:	c3                   	ret
  50844c:	cc                   	int3
  50844d:	cc                   	int3
  50844e:	cc                   	int3
  50844f:	cc                   	int3
  508450:	8b c1                	mov    eax,ecx
  508452:	c2 08 00             	ret    0x8
  508455:	cc                   	int3
  508456:	cc                   	int3
  508457:	cc                   	int3
  508458:	cc                   	int3
  508459:	cc                   	int3
  50845a:	cc                   	int3
  50845b:	cc                   	int3
  50845c:	cc                   	int3
  50845d:	cc                   	int3
  50845e:	cc                   	int3
  50845f:	cc                   	int3
  508460:	8b c1                	mov    eax,ecx
  508462:	c2 08 00             	ret    0x8
  508465:	cc                   	int3
  508466:	cc                   	int3
  508467:	cc                   	int3
  508468:	cc                   	int3
  508469:	cc                   	int3
  50846a:	cc                   	int3
  50846b:	cc                   	int3
  50846c:	cc                   	int3
  50846d:	cc                   	int3
  50846e:	cc                   	int3
  50846f:	cc                   	int3
  508470:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  508474:	56                   	push   esi
  508475:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  508479:	57                   	push   edi
  50847a:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  50847e:	50                   	push   eax
  50847f:	51                   	push   ecx
  508480:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  508484:	51                   	push   ecx
  508485:	56                   	push   esi
  508486:	57                   	push   edi
  508487:	e8 94 c6 ff ff       	call   0x504b20
  50848c:	83 c4 14             	add    esp,0x14
  50848f:	8d 04 f7             	lea    eax,[edi+esi*8]
  508492:	5f                   	pop    edi
  508493:	5e                   	pop    esi
  508494:	c2 0c 00             	ret    0xc
  508497:	cc                   	int3
  508498:	cc                   	int3
  508499:	cc                   	int3
  50849a:	cc                   	int3
  50849b:	cc                   	int3
  50849c:	cc                   	int3
  50849d:	cc                   	int3
  50849e:	cc                   	int3
  50849f:	cc                   	int3
  5084a0:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  5084a4:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  5084a8:	50                   	push   eax
  5084a9:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  5084ad:	51                   	push   ecx
  5084ae:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  5084b2:	51                   	push   ecx
  5084b3:	52                   	push   edx
  5084b4:	50                   	push   eax
  5084b5:	e8 b6 c6 ff ff       	call   0x504b70
  5084ba:	83 c4 14             	add    esp,0x14
  5084bd:	c2 0c 00             	ret    0xc
  5084c0:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  5084c4:	56                   	push   esi
  5084c5:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  5084c9:	2b ce                	sub    ecx,esi
  5084cb:	c1 f9 03             	sar    ecx,0x3
  5084ce:	85 c9                	test   ecx,ecx
  5084d0:	7e 2e                	jle    0x508500
  5084d2:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  5084d6:	57                   	push   edi
  5084d7:	8b 38                	mov    edi,DWORD PTR [eax]
  5084d9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  5084e0:	8b c1                	mov    eax,ecx
  5084e2:	99                   	cdq
  5084e3:	2b c2                	sub    eax,edx
  5084e5:	d1 f8                	sar    eax,1
  5084e7:	39 3c c6             	cmp    DWORD PTR [esi+eax*8],edi
  5084ea:	73 0d                	jae    0x5084f9
  5084ec:	83 ca ff             	or     edx,0xffffffff
  5084ef:	2b d0                	sub    edx,eax
  5084f1:	8d 74 c6 08          	lea    esi,[esi+eax*8+0x8]
  5084f5:	03 ca                	add    ecx,edx
  5084f7:	eb 02                	jmp    0x5084fb
  5084f9:	8b c8                	mov    ecx,eax
  5084fb:	85 c9                	test   ecx,ecx
  5084fd:	7f e1                	jg     0x5084e0
  5084ff:	5f                   	pop    edi
  508500:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  508504:	89 30                	mov    DWORD PTR [eax],esi
  508506:	5e                   	pop    esi
  508507:	c3                   	ret
  508508:	cc                   	int3
  508509:	cc                   	int3
  50850a:	cc                   	int3
  50850b:	cc                   	int3
  50850c:	cc                   	int3
  50850d:	cc                   	int3
  50850e:	cc                   	int3
  50850f:	cc                   	int3
  508510:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  508514:	56                   	push   esi
  508515:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  508519:	2b ce                	sub    ecx,esi
  50851b:	c1 f9 03             	sar    ecx,0x3
  50851e:	85 c9                	test   ecx,ecx
  508520:	7e 2e                	jle    0x508550
  508522:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  508526:	57                   	push   edi
  508527:	8b 38                	mov    edi,DWORD PTR [eax]
  508529:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  508530:	8b c1                	mov    eax,ecx
  508532:	99                   	cdq
  508533:	2b c2                	sub    eax,edx
  508535:	d1 f8                	sar    eax,1
  508537:	3b 3c c6             	cmp    edi,DWORD PTR [esi+eax*8]
  50853a:	72 0d                	jb     0x508549
  50853c:	83 ca ff             	or     edx,0xffffffff
  50853f:	2b d0                	sub    edx,eax
  508541:	8d 74 c6 08          	lea    esi,[esi+eax*8+0x8]
  508545:	03 ca                	add    ecx,edx
  508547:	eb 02                	jmp    0x50854b
  508549:	8b c8                	mov    ecx,eax
  50854b:	85 c9                	test   ecx,ecx
  50854d:	7f e1                	jg     0x508530
  50854f:	5f                   	pop    edi
  508550:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  508554:	89 30                	mov    DWORD PTR [eax],esi
  508556:	5e                   	pop    esi
  508557:	c3                   	ret
  508558:	cc                   	int3
  508559:	cc                   	int3
  50855a:	cc                   	int3
  50855b:	cc                   	int3
  50855c:	cc                   	int3
  50855d:	cc                   	int3
  50855e:	cc                   	int3
  50855f:	cc                   	int3
  508560:	6a ff                	push   0xffffffff
  508562:	68 e8 de 86 00       	push   0x86dee8
  508567:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50856d:	50                   	push   eax
  50856e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  508575:	83 ec 18             	sub    esp,0x18
  508578:	55                   	push   ebp
  508579:	8b e9                	mov    ebp,ecx
  50857b:	89 6c 24 0c          	mov    DWORD PTR [esp+0xc],ebp
  50857f:	33 c0                	xor    eax,eax
  508581:	b9 71 5b 91 00       	mov    ecx,0x915b71
  508586:	80 39 00             	cmp    BYTE PTR [ecx],0x0
  508589:	74 1e                	je     0x5085a9
  50858b:	83 c1 10             	add    ecx,0x10
  50858e:	40                   	inc    eax
  50858f:	81 f9 71 5f 91 00    	cmp    ecx,0x915f71
  508595:	7c ef                	jl     0x508586
  508597:	5d                   	pop    ebp
  508598:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  50859c:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  5085a3:	83 c4 24             	add    esp,0x24
  5085a6:	c2 14 00             	ret    0x14
  5085a9:	c1 e0 04             	shl    eax,0x4
  5085ac:	53                   	push   ebx
  5085ad:	8d 98 70 5b 91 00    	lea    ebx,[eax+0x915b70]
  5085b3:	85 db                	test   ebx,ebx
  5085b5:	89 a8 7c 5b 91 00    	mov    DWORD PTR [eax+0x915b7c],ebp
  5085bb:	c6 80 71 5b 91 00 01 	mov    BYTE PTR [eax+0x915b71],0x1
  5085c2:	0f 84 9b 01 00 00    	je     0x508763
  5085c8:	8a 44 24 40          	mov    al,BYTE PTR [esp+0x40]
  5085cc:	8b 4c 24 38          	mov    ecx,DWORD PTR [esp+0x38]
  5085d0:	8b 54 24 3c          	mov    edx,DWORD PTR [esp+0x3c]
  5085d4:	88 03                	mov    BYTE PTR [ebx],al
  5085d6:	8d 44 24 18          	lea    eax,[esp+0x18]
  5085da:	89 4b 04             	mov    DWORD PTR [ebx+0x4],ecx
  5085dd:	56                   	push   esi
  5085de:	8b c8                	mov    ecx,eax
  5085e0:	57                   	push   edi
  5085e1:	89 53 08             	mov    DWORD PTR [ebx+0x8],edx
  5085e4:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  5085e8:	89 4c 24 24          	mov    DWORD PTR [esp+0x24],ecx
  5085ec:	8b 74 24 3c          	mov    esi,DWORD PTR [esp+0x3c]
  5085f0:	8d 14 b6             	lea    edx,[esi+esi*4]
  5085f3:	c1 e2 02             	shl    edx,0x2
  5085f6:	6a 40                	push   0x40
  5085f8:	52                   	push   edx
  5085f9:	c7 44 24 38 00 00 00 	mov    DWORD PTR [esp+0x38],0x0
  508600:	00 
  508601:	e8 6a d4 f5 ff       	call   0x465a70
  508606:	83 c4 08             	add    esp,0x8
  508609:	85 f6                	test   esi,esi
  50860b:	8b f8                	mov    edi,eax
  50860d:	89 7c 24 1c          	mov    DWORD PTR [esp+0x1c],edi
  508611:	c7 44 24 14 ff ff ff 	mov    DWORD PTR [esp+0x14],0x7fffffff
  508618:	7f 
  508619:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  508620:	00 
  508621:	0f 8e 8f 00 00 00    	jle    0x5086b6
  508627:	83 c7 08             	add    edi,0x8
  50862a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  508630:	8b 44 24 38          	mov    eax,DWORD PTR [esp+0x38]
  508634:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  508638:	8b 2c 88             	mov    ebp,DWORD PTR [eax+ecx*4]
  50863b:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  50863f:	55                   	push   ebp
  508640:	e8 0b 85 ff ff       	call   0x500b50
  508645:	8b f0                	mov    esi,eax
  508647:	85 f6                	test   esi,esi
  508649:	74 52                	je     0x50869d
  50864b:	8a 46 0e             	mov    al,BYTE PTR [esi+0xe]
  50864e:	84 c0                	test   al,al
  508650:	75 4b                	jne    0x50869d
  508652:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  508655:	85 c0                	test   eax,eax
  508657:	74 44                	je     0x50869d
  508659:	8b 56 28             	mov    edx,DWORD PTR [esi+0x28]
  50865c:	6a 18                	push   0x18
  50865e:	6a 00                	push   0x0
  508660:	52                   	push   edx
  508661:	50                   	push   eax
  508662:	55                   	push   ebp
  508663:	e8 a8 2b ff ff       	call   0x4fb210
  508668:	83 c4 14             	add    esp,0x14
  50866b:	85 c0                	test   eax,eax
  50866d:	74 2e                	je     0x50869d
  50866f:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  508672:	89 47 04             	mov    DWORD PTR [edi+0x4],eax
  508675:	3b 4c 24 14          	cmp    ecx,DWORD PTR [esp+0x14]
  508679:	89 4f 08             	mov    DWORD PTR [edi+0x8],ecx
  50867c:	89 37                	mov    DWORD PTR [edi],esi
  50867e:	73 04                	jae    0x508684
  508680:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  508684:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  508688:	8d 47 f8             	lea    eax,[edi-0x8]
  50868b:	89 01                	mov    DWORD PTR [ecx],eax
  50868d:	89 44 24 24          	mov    DWORD PTR [esp+0x24],eax
  508691:	89 4f fc             	mov    DWORD PTR [edi-0x4],ecx
  508694:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  508698:	89 08                	mov    DWORD PTR [eax],ecx
  50869a:	83 c7 14             	add    edi,0x14
  50869d:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  5086a1:	8b 4c 24 3c          	mov    ecx,DWORD PTR [esp+0x3c]
  5086a5:	40                   	inc    eax
  5086a6:	3b c1                	cmp    eax,ecx
  5086a8:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  5086ac:	7c 82                	jl     0x508630
  5086ae:	8b 6c 24 18          	mov    ebp,DWORD PTR [esp+0x18]
  5086b2:	8b 7c 24 1c          	mov    edi,DWORD PTR [esp+0x1c]
  5086b6:	8b 44 24 48          	mov    eax,DWORD PTR [esp+0x48]
  5086ba:	85 c0                	test   eax,eax
  5086bc:	75 0a                	jne    0x5086c8
  5086be:	6a 00                	push   0x0
  5086c0:	e8 bb b9 f5 ff       	call   0x464080
  5086c5:	83 c4 04             	add    esp,0x4
  5086c8:	68 f0 b4 4f 00       	push   0x4fb4f0
  5086cd:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  5086d1:	e8 5a a1 f5 ff       	call   0x462830
  5086d6:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  5086da:	8d 54 24 20          	lea    edx,[esp+0x20]
  5086de:	3b f2                	cmp    esi,edx
  5086e0:	74 1a                	je     0x5086fc
  5086e2:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  5086e5:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  5086e8:	50                   	push   eax
  5086e9:	51                   	push   ecx
  5086ea:	53                   	push   ebx
  5086eb:	8b cd                	mov    ecx,ebp
  5086ed:	e8 8e 86 ff ff       	call   0x500d80
  5086f2:	8b 36                	mov    esi,DWORD PTR [esi]
  5086f4:	8d 54 24 20          	lea    edx,[esp+0x20]
  5086f8:	3b f2                	cmp    esi,edx
  5086fa:	75 e6                	jne    0x5086e2
  5086fc:	8d 44 24 20          	lea    eax,[esp+0x20]
  508700:	8b c8                	mov    ecx,eax
  508702:	57                   	push   edi
  508703:	89 44 24 24          	mov    DWORD PTR [esp+0x24],eax
  508707:	89 4c 24 28          	mov    DWORD PTR [esp+0x28],ecx
  50870b:	e8 e0 ce f5 ff       	call   0x4655f0
  508710:	83 c4 04             	add    esp,0x4
  508713:	66 83 7b 02 00       	cmp    WORD PTR [ebx+0x2],0x0
  508718:	5f                   	pop    edi
  508719:	5e                   	pop    esi
  50871a:	75 1a                	jne    0x508736
  50871c:	8b 44 24 38          	mov    eax,DWORD PTR [esp+0x38]
  508720:	85 c0                	test   eax,eax
  508722:	74 12                	je     0x508736
  508724:	8b 54 24 3c          	mov    edx,DWORD PTR [esp+0x3c]
  508728:	52                   	push   edx
  508729:	50                   	push   eax
  50872a:	c6 43 01 00          	mov    BYTE PTR [ebx+0x1],0x0
  50872e:	e8 0d 26 14 00       	call   0x64ad40
  508733:	83 c4 08             	add    esp,0x8
  508736:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  50873a:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50873e:	3b c1                	cmp    eax,ecx
  508740:	74 21                	je     0x508763
  508742:	8b 08                	mov    ecx,DWORD PTR [eax]
  508744:	8b d0                	mov    edx,eax
  508746:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  508749:	89 08                	mov    DWORD PTR [eax],ecx
  50874b:	52                   	push   edx
  50874c:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50874f:	e8 ac a3 14 00       	call   0x652b00
  508754:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  508758:	8d 54 24 1c          	lea    edx,[esp+0x1c]
  50875c:	83 c4 04             	add    esp,0x4
  50875f:	3b c2                	cmp    eax,edx
  508761:	75 df                	jne    0x508742
  508763:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  508767:	5b                   	pop    ebx
  508768:	5d                   	pop    ebp
  508769:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  508770:	83 c4 24             	add    esp,0x24
  508773:	c2 14 00             	ret    0x14
  508776:	cc                   	int3
  508777:	cc                   	int3
  508778:	cc                   	int3
  508779:	cc                   	int3
  50877a:	cc                   	int3
  50877b:	cc                   	int3
  50877c:	cc                   	int3
  50877d:	cc                   	int3
  50877e:	cc                   	int3
  50877f:	cc                   	int3
  508780:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  508784:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  508788:	50                   	push   eax
  508789:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50878d:	52                   	push   edx
  50878e:	50                   	push   eax
  50878f:	6a 01                	push   0x1
  508791:	8d 54 24 14          	lea    edx,[esp+0x14]
  508795:	52                   	push   edx
  508796:	e8 c5 fd ff ff       	call   0x508560
  50879b:	c2 10 00             	ret    0x10
  50879e:	cc                   	int3
  50879f:	cc                   	int3
  5087a0:	6a ff                	push   0xffffffff
  5087a2:	68 0b df 86 00       	push   0x86df0b
  5087a7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  5087ad:	50                   	push   eax
  5087ae:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  5087b5:	81 ec 24 01 00 00    	sub    esp,0x124
  5087bb:	53                   	push   ebx
  5087bc:	55                   	push   ebp
  5087bd:	8d 44 24 08          	lea    eax,[esp+0x8]
  5087c1:	89 4c 24 1c          	mov    DWORD PTR [esp+0x1c],ecx
  5087c5:	33 ed                	xor    ebp,ebp
  5087c7:	56                   	push   esi
  5087c8:	8b c8                	mov    ecx,eax
  5087ca:	57                   	push   edi
  5087cb:	89 6c 24 18          	mov    DWORD PTR [esp+0x18],ebp
  5087cf:	89 6c 24 1c          	mov    DWORD PTR [esp+0x1c],ebp
  5087d3:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  5087d7:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  5087db:	8b b4 24 48 01 00 00 	mov    esi,DWORD PTR [esp+0x148]
  5087e2:	8d 14 b6             	lea    edx,[esi+esi*4]
  5087e5:	c1 e2 02             	shl    edx,0x2
  5087e8:	6a 40                	push   0x40
  5087ea:	52                   	push   edx
  5087eb:	89 ac 24 44 01 00 00 	mov    DWORD PTR [esp+0x144],ebp
  5087f2:	e8 79 d2 f5 ff       	call   0x465a70
  5087f7:	83 c4 08             	add    esp,0x8
  5087fa:	3b f5                	cmp    esi,ebp
  5087fc:	89 44 24 30          	mov    DWORD PTR [esp+0x30],eax
  508800:	7e 7c                	jle    0x50887e
  508802:	8b d8                	mov    ebx,eax
  508804:	eb 0a                	jmp    0x508810
  508806:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  50880d:	8d 49 00             	lea    ecx,[ecx+0x0]
  508810:	8b 84 24 44 01 00 00 	mov    eax,DWORD PTR [esp+0x144]
  508817:	8b 3c a8             	mov    edi,DWORD PTR [eax+ebp*4]
  50881a:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  50881e:	57                   	push   edi
  50881f:	e8 2c 83 ff ff       	call   0x500b50
  508824:	8b f0                	mov    esi,eax
  508826:	85 f6                	test   esi,esi
  508828:	74 48                	je     0x508872
  50882a:	8a 46 0e             	mov    al,BYTE PTR [esi+0xe]
  50882d:	84 c0                	test   al,al
  50882f:	75 41                	jne    0x508872
  508831:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  508834:	85 c0                	test   eax,eax
  508836:	74 3a                	je     0x508872
  508838:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  50883b:	6a 18                	push   0x18
  50883d:	6a 00                	push   0x0
  50883f:	51                   	push   ecx
  508840:	50                   	push   eax
  508841:	57                   	push   edi
  508842:	e8 c9 29 ff ff       	call   0x4fb210
  508847:	83 c4 14             	add    esp,0x14
  50884a:	85 c0                	test   eax,eax
  50884c:	74 24                	je     0x508872
  50884e:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508851:	8b cb                	mov    ecx,ebx
  508853:	89 41 0c             	mov    DWORD PTR [ecx+0xc],eax
  508856:	89 51 10             	mov    DWORD PTR [ecx+0x10],edx
  508859:	89 71 08             	mov    DWORD PTR [ecx+0x8],esi
  50885c:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  508860:	89 08                	mov    DWORD PTR [eax],ecx
  508862:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  508866:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  508869:	8d 44 24 10          	lea    eax,[esp+0x10]
  50886d:	83 c3 14             	add    ebx,0x14
  508870:	89 01                	mov    DWORD PTR [ecx],eax
  508872:	8b 84 24 48 01 00 00 	mov    eax,DWORD PTR [esp+0x148]
  508879:	45                   	inc    ebp
  50887a:	3b e8                	cmp    ebp,eax
  50887c:	7c 92                	jl     0x508810
  50887e:	68 f0 b4 4f 00       	push   0x4fb4f0
  508883:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  508887:	e8 a4 9f f5 ff       	call   0x462830
  50888c:	33 ed                	xor    ebp,ebp
  50888e:	89 6c 24 20          	mov    DWORD PTR [esp+0x20],ebp
  508892:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  508896:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  50889a:	3b c1                	cmp    eax,ecx
  50889c:	c7 44 24 2c 00 00 00 	mov    DWORD PTR [esp+0x2c],0x0
  5088a3:	00 
  5088a4:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  5088a8:	0f 84 77 01 00 00    	je     0x508a25
  5088ae:	8b ff                	mov    edi,edi
  5088b0:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  5088b4:	8b 70 0c             	mov    esi,DWORD PTR [eax+0xc]
  5088b7:	66 83 7e 12 00       	cmp    WORD PTR [esi+0x12],0x0
  5088bc:	8b 0e                	mov    ecx,DWORD PTR [esi]
  5088be:	0f 85 4b 01 00 00    	jne    0x508a0f
  5088c4:	8a 56 11             	mov    dl,BYTE PTR [esi+0x11]
  5088c7:	f6 c2 10             	test   dl,0x10
  5088ca:	0f 85 3f 01 00 00    	jne    0x508a0f
  5088d0:	3b 4c 24 2c          	cmp    ecx,DWORD PTR [esp+0x2c]
  5088d4:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  5088d7:	0f 84 32 01 00 00    	je     0x508a0f
  5088dd:	85 ed                	test   ebp,ebp
  5088df:	89 4c 24 2c          	mov    DWORD PTR [esp+0x2c],ecx
  5088e3:	0f 85 8b 00 00 00    	jne    0x508974
  5088e9:	f6 c2 01             	test   dl,0x1
  5088ec:	b9 f0 9d 89 00       	mov    ecx,0x899df0
  5088f1:	75 05                	jne    0x5088f8
  5088f3:	b9 78 09 89 00       	mov    ecx,0x890978
  5088f8:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  5088fb:	51                   	push   ecx
  5088fc:	52                   	push   edx
  5088fd:	8d 44 24 3c          	lea    eax,[esp+0x3c]
  508901:	68 40 3b 89 00       	push   0x893b40
  508906:	50                   	push   eax
  508907:	e8 b4 be f5 ff       	call   0x4647c0
  50890c:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  508910:	8b 7e 08             	mov    edi,DWORD PTR [esi+0x8]
  508913:	8b 11                	mov    edx,DWORD PTR [ecx]
  508915:	8a 46 11             	mov    al,BYTE PTR [esi+0x11]
  508918:	83 c4 10             	add    esp,0x10
  50891b:	03 fa                	add    edi,edx
  50891d:	a8 01                	test   al,0x1
  50891f:	bb 00 20 00 00       	mov    ebx,0x2000
  508924:	74 07                	je     0x50892d
  508926:	bb 40 20 00 00       	mov    ebx,0x2040
  50892b:	eb 16                	jmp    0x508943
  50892d:	8b 84 24 4c 01 00 00 	mov    eax,DWORD PTR [esp+0x14c]
  508934:	85 c0                	test   eax,eax
  508936:	74 0b                	je     0x508943
  508938:	8b d8                	mov    ebx,eax
  50893a:	83 e3 0f             	and    ebx,0xf
  50893d:	81 cb 00 20 00 00    	or     ebx,0x2000
  508943:	53                   	push   ebx
  508944:	e8 37 b7 f5 ff       	call   0x464080
  508949:	83 c4 04             	add    esp,0x4
  50894c:	3b c7                	cmp    eax,edi
  50894e:	7e 12                	jle    0x508962
  508950:	53                   	push   ebx
  508951:	57                   	push   edi
  508952:	e8 19 d1 f5 ff       	call   0x465a70
  508957:	83 c4 08             	add    esp,0x8
  50895a:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  50895d:	e9 ad 00 00 00       	jmp    0x508a0f
  508962:	f6 c3 0f             	test   bl,0xf
  508965:	75 04                	jne    0x50896b
  508967:	01 7c 24 1c          	add    DWORD PTR [esp+0x1c],edi
  50896b:	01 7c 24 18          	add    DWORD PTR [esp+0x18],edi
  50896f:	e9 9b 00 00 00       	jmp    0x508a0f
  508974:	83 fd 01             	cmp    ebp,0x1
  508977:	0f 85 33 01 00 00    	jne    0x508ab0
  50897d:	f6 c2 01             	test   dl,0x1
  508980:	0f 84 89 00 00 00    	je     0x508a0f
  508986:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  508989:	52                   	push   edx
  50898a:	8d 84 24 b8 00 00 00 	lea    eax,[esp+0xb8]
  508991:	68 f8 41 89 00       	push   0x8941f8
  508996:	50                   	push   eax
  508997:	e8 24 be f5 ff       	call   0x4647c0
  50899c:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  5089a0:	8b 7e 0c             	mov    edi,DWORD PTR [esi+0xc]
  5089a3:	8b 11                	mov    edx,DWORD PTR [ecx]
  5089a5:	8b 84 24 58 01 00 00 	mov    eax,DWORD PTR [esp+0x158]
  5089ac:	83 c4 0c             	add    esp,0xc
  5089af:	03 fa                	add    edi,edx
  5089b1:	85 c0                	test   eax,eax
  5089b3:	bb 00 20 00 00       	mov    ebx,0x2000
  5089b8:	74 0b                	je     0x5089c5
  5089ba:	8b d8                	mov    ebx,eax
  5089bc:	83 e3 0f             	and    ebx,0xf
  5089bf:	81 cb 00 20 00 00    	or     ebx,0x2000
  5089c5:	8b 6e 14             	mov    ebp,DWORD PTR [esi+0x14]
  5089c8:	53                   	push   ebx
  5089c9:	c7 46 14 00 00 00 00 	mov    DWORD PTR [esi+0x14],0x0
  5089d0:	e8 ab b6 f5 ff       	call   0x464080
  5089d5:	83 c4 04             	add    esp,0x4
  5089d8:	3b c7                	cmp    eax,edi
  5089da:	7e 0f                	jle    0x5089eb
  5089dc:	53                   	push   ebx
  5089dd:	57                   	push   edi
  5089de:	e8 8d d0 f5 ff       	call   0x465a70
  5089e3:	83 c4 08             	add    esp,0x8
  5089e6:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  5089e9:	eb 13                	jmp    0x5089fe
  5089eb:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  5089ef:	03 cf                	add    ecx,edi
  5089f1:	f6 c3 0f             	test   bl,0xf
  5089f4:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  5089f8:	75 04                	jne    0x5089fe
  5089fa:	01 7c 24 1c          	add    DWORD PTR [esp+0x1c],edi
  5089fe:	85 ed                	test   ebp,ebp
  508a00:	74 09                	je     0x508a0b
  508a02:	55                   	push   ebp
  508a03:	e8 e8 cb f5 ff       	call   0x4655f0
  508a08:	83 c4 04             	add    esp,0x4
  508a0b:	8b 6c 24 20          	mov    ebp,DWORD PTR [esp+0x20]
  508a0f:	8b 54 24 28          	mov    edx,DWORD PTR [esp+0x28]
  508a13:	8b 02                	mov    eax,DWORD PTR [edx]
  508a15:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  508a19:	3b c1                	cmp    eax,ecx
  508a1b:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  508a1f:	0f 85 8b fe ff ff    	jne    0x5088b0
  508a25:	45                   	inc    ebp
  508a26:	83 fd 03             	cmp    ebp,0x3
  508a29:	89 6c 24 20          	mov    DWORD PTR [esp+0x20],ebp
  508a2d:	0f 8c 5f fe ff ff    	jl     0x508892
  508a33:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  508a37:	8d 54 24 10          	lea    edx,[esp+0x10]
  508a3b:	8b c2                	mov    eax,edx
  508a3d:	51                   	push   ecx
  508a3e:	89 54 24 14          	mov    DWORD PTR [esp+0x14],edx
  508a42:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  508a46:	e8 a5 cb f5 ff       	call   0x4655f0
  508a4b:	8a 84 24 54 01 00 00 	mov    al,BYTE PTR [esp+0x154]
  508a52:	83 c4 04             	add    esp,0x4
  508a55:	84 c0                	test   al,al
  508a57:	5f                   	pop    edi
  508a58:	5e                   	pop    esi
  508a59:	5d                   	pop    ebp
  508a5a:	5b                   	pop    ebx
  508a5b:	74 0d                	je     0x508a6a
  508a5d:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  508a61:	85 c0                	test   eax,eax
  508a63:	74 05                	je     0x508a6a
  508a65:	e8 b6 42 f5 ff       	call   0x45cd20
  508a6a:	8b 04 24             	mov    eax,DWORD PTR [esp]
  508a6d:	8d 14 24             	lea    edx,[esp]
  508a70:	3b c2                	cmp    eax,edx
  508a72:	74 21                	je     0x508a95
  508a74:	8b 08                	mov    ecx,DWORD PTR [eax]
  508a76:	8b d0                	mov    edx,eax
  508a78:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  508a7b:	89 08                	mov    DWORD PTR [eax],ecx
  508a7d:	52                   	push   edx
  508a7e:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  508a81:	e8 7a a0 14 00       	call   0x652b00
  508a86:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  508a8a:	8d 4c 24 04          	lea    ecx,[esp+0x4]
  508a8e:	83 c4 04             	add    esp,0x4
  508a91:	3b c1                	cmp    eax,ecx
  508a93:	75 df                	jne    0x508a74
  508a95:	8b 8c 24 24 01 00 00 	mov    ecx,DWORD PTR [esp+0x124]
  508a9c:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  508aa0:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  508aa7:	81 c4 30 01 00 00    	add    esp,0x130
  508aad:	c2 10 00             	ret    0x10
  508ab0:	83 fd 02             	cmp    ebp,0x2
  508ab3:	0f 85 56 ff ff ff    	jne    0x508a0f
  508ab9:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  508abc:	85 c0                	test   eax,eax
  508abe:	0f 84 4b ff ff ff    	je     0x508a0f
  508ac4:	50                   	push   eax
  508ac5:	e8 26 cb f5 ff       	call   0x4655f0
  508aca:	83 c4 04             	add    esp,0x4
  508acd:	c7 46 14 00 00 00 00 	mov    DWORD PTR [esi+0x14],0x0
  508ad4:	e9 36 ff ff ff       	jmp    0x508a0f
  508ad9:	cc                   	int3
  508ada:	cc                   	int3
  508adb:	cc                   	int3
  508adc:	cc                   	int3
  508add:	cc                   	int3
  508ade:	cc                   	int3
  508adf:	cc                   	int3
  508ae0:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  508ae4:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  508ae8:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  508aec:	50                   	push   eax
  508aed:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  508af1:	51                   	push   ecx
  508af2:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  508af6:	52                   	push   edx
  508af7:	50                   	push   eax
  508af8:	51                   	push   ecx
  508af9:	b9 60 a0 91 00       	mov    ecx,0x91a060
  508afe:	e8 5d fa ff ff       	call   0x508560
  508b03:	c3                   	ret
  508b04:	cc                   	int3
  508b05:	cc                   	int3
  508b06:	cc                   	int3
  508b07:	cc                   	int3
  508b08:	cc                   	int3
  508b09:	cc                   	int3
  508b0a:	cc                   	int3
  508b0b:	cc                   	int3
  508b0c:	cc                   	int3
  508b0d:	cc                   	int3
  508b0e:	cc                   	int3
  508b0f:	cc                   	int3
  508b10:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  508b14:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  508b18:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  508b1c:	50                   	push   eax
  508b1d:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  508b21:	51                   	push   ecx
  508b22:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  508b26:	52                   	push   edx
  508b27:	50                   	push   eax
  508b28:	51                   	push   ecx
  508b29:	b9 98 a0 91 00       	mov    ecx,0x91a098
  508b2e:	e8 2d fa ff ff       	call   0x508560
  508b33:	c3                   	ret
  508b34:	cc                   	int3
  508b35:	cc                   	int3
  508b36:	cc                   	int3
  508b37:	cc                   	int3
  508b38:	cc                   	int3
  508b39:	cc                   	int3
  508b3a:	cc                   	int3
  508b3b:	cc                   	int3
  508b3c:	cc                   	int3
  508b3d:	cc                   	int3
  508b3e:	cc                   	int3
  508b3f:	cc                   	int3
  508b40:	55                   	push   ebp
  508b41:	56                   	push   esi
  508b42:	57                   	push   edi
  508b43:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  508b47:	8b 87 80 00 00 00    	mov    eax,DWORD PTR [edi+0x80]
  508b4d:	8d af 80 00 00 00    	lea    ebp,[edi+0x80]
  508b53:	3b c5                	cmp    eax,ebp
  508b55:	8b f1                	mov    esi,ecx
  508b57:	74 3c                	je     0x508b95
  508b59:	53                   	push   ebx
  508b5a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  508b60:	0f b7 4f 1e          	movzx  ecx,WORD PTR [edi+0x1e]
  508b64:	8b 54 8e 04          	mov    edx,DWORD PTR [esi+ecx*4+0x4]
  508b68:	8b 18                	mov    ebx,DWORD PTR [eax]
  508b6a:	4a                   	dec    edx
  508b6b:	89 54 8e 04          	mov    DWORD PTR [esi+ecx*4+0x4],edx
  508b6f:	ff 0e                	dec    DWORD PTR [esi]
  508b71:	66 ff 4f 1c          	dec    WORD PTR [edi+0x1c]
  508b75:	8b 08                	mov    ecx,DWORD PTR [eax]
  508b77:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  508b7a:	89 0a                	mov    DWORD PTR [edx],ecx
  508b7c:	50                   	push   eax
  508b7d:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  508b80:	a1 60 60 91 00       	mov    eax,ds:0x916060
  508b85:	50                   	push   eax
  508b86:	e8 15 b1 f5 ff       	call   0x463ca0
  508b8b:	83 c4 08             	add    esp,0x8
  508b8e:	3b dd                	cmp    ebx,ebp
  508b90:	8b c3                	mov    eax,ebx
  508b92:	75 cc                	jne    0x508b60
  508b94:	5b                   	pop    ebx
  508b95:	5f                   	pop    edi
  508b96:	5e                   	pop    esi
  508b97:	5d                   	pop    ebp
  508b98:	c2 04 00             	ret    0x4
  508b9b:	cc                   	int3
  508b9c:	cc                   	int3
  508b9d:	cc                   	int3
  508b9e:	cc                   	int3
  508b9f:	cc                   	int3
  508ba0:	55                   	push   ebp
  508ba1:	8b e9                	mov    ebp,ecx
  508ba3:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  508ba6:	57                   	push   edi
  508ba7:	8d 7d 08             	lea    edi,[ebp+0x8]
  508baa:	3b c7                	cmp    eax,edi
  508bac:	74 77                	je     0x508c25
  508bae:	53                   	push   ebx
  508baf:	8a 5c 24 10          	mov    bl,BYTE PTR [esp+0x10]
  508bb3:	56                   	push   esi
  508bb4:	84 db                	test   bl,bl
  508bb6:	8b 37                	mov    esi,DWORD PTR [edi]
  508bb8:	8b 06                	mov    eax,DWORD PTR [esi]
  508bba:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  508bbd:	89 01                	mov    DWORD PTR [ecx],eax
  508bbf:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  508bc2:	74 0d                	je     0x508bd1
  508bc4:	56                   	push   esi
  508bc5:	b9 c0 66 91 00       	mov    ecx,0x9166c0
  508bca:	e8 71 ff ff ff       	call   0x508b40
  508bcf:	eb 2d                	jmp    0x508bfe
  508bd1:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  508bd4:	c1 e8 03             	shr    eax,0x3
  508bd7:	a8 01                	test   al,0x1
  508bd9:	75 23                	jne    0x508bfe
  508bdb:	8b 86 80 00 00 00    	mov    eax,DWORD PTR [esi+0x80]
  508be1:	8d 8e 80 00 00 00    	lea    ecx,[esi+0x80]
  508be7:	3b c1                	cmp    eax,ecx
  508be9:	74 0f                	je     0x508bfa
  508beb:	eb 03                	jmp    0x508bf0
  508bed:	8d 49 00             	lea    ecx,[ecx+0x0]
  508bf0:	83 48 5c 01          	or     DWORD PTR [eax+0x5c],0x1
  508bf4:	8b 00                	mov    eax,DWORD PTR [eax]
  508bf6:	3b c1                	cmp    eax,ecx
  508bf8:	75 f6                	jne    0x508bf0
  508bfa:	83 4e 18 08          	or     DWORD PTR [esi+0x18],0x8
  508bfe:	8b ce                	mov    ecx,esi
  508c00:	e8 8b f2 ff ff       	call   0x507e90
  508c05:	8b 0d 64 60 91 00    	mov    ecx,DWORD PTR ds:0x916064
  508c0b:	56                   	push   esi
  508c0c:	51                   	push   ecx
  508c0d:	e8 8e b0 f5 ff       	call   0x463ca0
  508c12:	83 c4 08             	add    esp,0x8
  508c15:	66 ff 4d 1c          	dec    WORD PTR [ebp+0x1c]
  508c19:	ff 0d 54 6a 91 00    	dec    DWORD PTR ds:0x916a54
  508c1f:	39 3f                	cmp    DWORD PTR [edi],edi
  508c21:	75 91                	jne    0x508bb4
  508c23:	5e                   	pop    esi
  508c24:	5b                   	pop    ebx
  508c25:	5f                   	pop    edi
  508c26:	5d                   	pop    ebp
  508c27:	c2 04 00             	ret    0x4
  508c2a:	cc                   	int3
  508c2b:	cc                   	int3
  508c2c:	cc                   	int3
  508c2d:	cc                   	int3
  508c2e:	cc                   	int3
  508c2f:	cc                   	int3
