
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00488f70 <.text+0x87f70>:
  488f70:	81 ec 54 03 00 00    	sub    esp,0x354
  488f76:	53                   	push   ebx
  488f77:	55                   	push   ebp
  488f78:	8b ac 24 64 03 00 00 	mov    ebp,DWORD PTR [esp+0x364]
  488f7f:	56                   	push   esi
  488f80:	8b f1                	mov    esi,ecx
  488f82:	8d 45 0c             	lea    eax,[ebp+0xc]
  488f85:	8b 08                	mov    ecx,DWORD PTR [eax]
  488f87:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  488f8a:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  488f8d:	33 db                	xor    ebx,ebx
  488f8f:	89 4c 24 1c          	mov    DWORD PTR [esp+0x1c],ecx
  488f93:	57                   	push   edi
  488f94:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  488f98:	89 5c 24 50          	mov    DWORD PTR [esp+0x50],ebx
  488f9c:	89 5c 24 54          	mov    DWORD PTR [esp+0x54],ebx
  488fa0:	89 5c 24 58          	mov    DWORD PTR [esp+0x58],ebx
  488fa4:	89 5c 24 44          	mov    DWORD PTR [esp+0x44],ebx
  488fa8:	89 5c 24 48          	mov    DWORD PTR [esp+0x48],ebx
  488fac:	89 5c 24 4c          	mov    DWORD PTR [esp+0x4c],ebx
  488fb0:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  488fb4:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  488fb8:	e8 c3 f6 ff ff       	call   0x488680
  488fbd:	dd d8                	fstp   st(0)
  488fbf:	8a 86 c8 00 00 00    	mov    al,BYTE PTR [esi+0xc8]
  488fc5:	3a c3                	cmp    al,bl
  488fc7:	8b bc 24 68 03 00 00 	mov    edi,DWORD PTR [esp+0x368]
  488fce:	74 0c                	je     0x488fdc
  488fd0:	38 9f c8 00 00 00    	cmp    BYTE PTR [edi+0xc8],bl
  488fd6:	88 5c 24 13          	mov    BYTE PTR [esp+0x13],bl
  488fda:	75 04                	jne    0x488fe0
  488fdc:	88 44 24 13          	mov    BYTE PTR [esp+0x13],al
  488fe0:	3a c3                	cmp    al,bl
  488fe2:	74 0e                	je     0x488ff2
  488fe4:	38 9f c8 00 00 00    	cmp    BYTE PTR [edi+0xc8],bl
  488fea:	74 06                	je     0x488ff2
  488fec:	88 5c 24 12          	mov    BYTE PTR [esp+0x12],bl
  488ff0:	eb 0a                	jmp    0x488ffc
  488ff2:	8a 8f c8 00 00 00    	mov    cl,BYTE PTR [edi+0xc8]
  488ff8:	88 4c 24 12          	mov    BYTE PTR [esp+0x12],cl
  488ffc:	38 5c 24 13          	cmp    BYTE PTR [esp+0x13],bl
  489000:	74 0e                	je     0x489010
  489002:	38 5c 24 12          	cmp    BYTE PTR [esp+0x12],bl
  489006:	74 08                	je     0x489010
  489008:	88 5c 24 13          	mov    BYTE PTR [esp+0x13],bl
  48900c:	88 5c 24 12          	mov    BYTE PTR [esp+0x12],bl
  489010:	8d 54 24 50          	lea    edx,[esp+0x50]
  489014:	52                   	push   edx
  489015:	55                   	push   ebp
  489016:	8b ce                	mov    ecx,esi
  489018:	e8 13 de ff ff       	call   0x486e30
  48901d:	d9 86 80 00 00 00    	fld    DWORD PTR [esi+0x80]
  489023:	d8 8e bc 00 00 00    	fmul   DWORD PTR [esi+0xbc]
  489029:	8d 84 24 e4 02 00 00 	lea    eax,[esp+0x2e4]
  489030:	50                   	push   eax
  489031:	56                   	push   esi
  489032:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  489036:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  48903a:	d9 86 84 00 00 00    	fld    DWORD PTR [esi+0x84]
  489040:	d8 8e c0 00 00 00    	fmul   DWORD PTR [esi+0xc0]
  489046:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  48904a:	d9 86 88 00 00 00    	fld    DWORD PTR [esi+0x88]
  489050:	d8 8e c4 00 00 00    	fmul   DWORD PTR [esi+0xc4]
  489056:	d9 5c 24 24          	fstp   DWORD PTR [esp+0x24]
  48905a:	e8 71 db ff ff       	call   0x486bd0
  48905f:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  489063:	8b 54 24 54          	mov    edx,DWORD PTR [esp+0x54]
  489067:	8b 44 24 58          	mov    eax,DWORD PTR [esp+0x58]
  48906b:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  48906f:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  489073:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  489077:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  48907b:	e8 00 f6 ff ff       	call   0x488680
  489080:	dd d8                	fstp   st(0)
  489082:	8d 4c 24 44          	lea    ecx,[esp+0x44]
  489086:	51                   	push   ecx
  489087:	55                   	push   ebp
  489088:	8b cf                	mov    ecx,edi
  48908a:	e8 a1 dd ff ff       	call   0x486e30
  48908f:	d9 87 80 00 00 00    	fld    DWORD PTR [edi+0x80]
  489095:	d8 8f bc 00 00 00    	fmul   DWORD PTR [edi+0xbc]
  48909b:	8d 94 24 24 03 00 00 	lea    edx,[esp+0x324]
  4890a2:	52                   	push   edx
  4890a3:	57                   	push   edi
  4890a4:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  4890a8:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  4890ac:	d9 87 84 00 00 00    	fld    DWORD PTR [edi+0x84]
  4890b2:	d8 8f c0 00 00 00    	fmul   DWORD PTR [edi+0xc0]
  4890b8:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  4890bc:	d9 87 88 00 00 00    	fld    DWORD PTR [edi+0x88]
  4890c2:	d8 8f c4 00 00 00    	fmul   DWORD PTR [edi+0xc4]
  4890c8:	d9 5c 24 24          	fstp   DWORD PTR [esp+0x24]
  4890cc:	e8 ff da ff ff       	call   0x486bd0
  4890d1:	8b 4c 24 48          	mov    ecx,DWORD PTR [esp+0x48]
  4890d5:	8b 44 24 44          	mov    eax,DWORD PTR [esp+0x44]
  4890d9:	8b 54 24 4c          	mov    edx,DWORD PTR [esp+0x4c]
  4890dd:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  4890e1:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  4890e5:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  4890e9:	89 54 24 1c          	mov    DWORD PTR [esp+0x1c],edx
  4890ed:	e8 8e f5 ff ff       	call   0x488680
  4890f2:	dd d8                	fstp   st(0)
  4890f4:	8d ae a4 00 00 00    	lea    ebp,[esi+0xa4]
  4890fa:	8b c5                	mov    eax,ebp
  4890fc:	8b 08                	mov    ecx,DWORD PTR [eax]
  4890fe:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  489101:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  489104:	89 54 24 60          	mov    DWORD PTR [esp+0x60],edx
  489108:	89 44 24 64          	mov    DWORD PTR [esp+0x64],eax
  48910c:	89 4c 24 5c          	mov    DWORD PTR [esp+0x5c],ecx
  489110:	8d 8e 98 00 00 00    	lea    ecx,[esi+0x98]
  489116:	8b d1                	mov    edx,ecx
  489118:	8b 02                	mov    eax,DWORD PTR [edx]
  48911a:	89 84 24 ac 00 00 00 	mov    DWORD PTR [esp+0xac],eax
  489121:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  489124:	8b 52 08             	mov    edx,DWORD PTR [edx+0x8]
  489127:	89 84 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],eax
  48912e:	8d 87 a4 00 00 00    	lea    eax,[edi+0xa4]
  489134:	89 84 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],eax
  48913b:	89 94 24 b4 00 00 00 	mov    DWORD PTR [esp+0xb4],edx
  489142:	8b 10                	mov    edx,DWORD PTR [eax]
  489144:	89 54 24 6c          	mov    DWORD PTR [esp+0x6c],edx
  489148:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  48914b:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  48914e:	89 ac 24 40 01 00 00 	mov    DWORD PTR [esp+0x140],ebp
  489155:	89 8c 24 04 01 00 00 	mov    DWORD PTR [esp+0x104],ecx
  48915c:	89 54 24 70          	mov    DWORD PTR [esp+0x70],edx
  489160:	89 44 24 74          	mov    DWORD PTR [esp+0x74],eax
  489164:	8d 87 98 00 00 00    	lea    eax,[edi+0x98]
  48916a:	89 84 24 f0 01 00 00 	mov    DWORD PTR [esp+0x1f0],eax
  489171:	8b 10                	mov    edx,DWORD PTR [eax]
  489173:	89 94 24 88 00 00 00 	mov    DWORD PTR [esp+0x88],edx
  48917a:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  48917d:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  489180:	89 84 24 90 00 00 00 	mov    DWORD PTR [esp+0x90],eax
  489187:	38 5c 24 13          	cmp    BYTE PTR [esp+0x13],bl
  48918b:	89 94 24 8c 00 00 00 	mov    DWORD PTR [esp+0x8c],edx
  489192:	74 0c                	je     0x4891a0
  489194:	8b 97 d0 00 00 00    	mov    edx,DWORD PTR [edi+0xd0]
  48919a:	89 54 24 2c          	mov    DWORD PTR [esp+0x2c],edx
  48919e:	eb 30                	jmp    0x4891d0
  4891a0:	38 5c 24 12          	cmp    BYTE PTR [esp+0x12],bl
  4891a4:	74 0c                	je     0x4891b2
  4891a6:	8b 86 d0 00 00 00    	mov    eax,DWORD PTR [esi+0xd0]
  4891ac:	89 44 24 2c          	mov    DWORD PTR [esp+0x2c],eax
  4891b0:	eb 1e                	jmp    0x4891d0
  4891b2:	d9 87 d0 00 00 00    	fld    DWORD PTR [edi+0xd0]
  4891b8:	d8 8e d0 00 00 00    	fmul   DWORD PTR [esi+0xd0]
  4891be:	d9 87 d0 00 00 00    	fld    DWORD PTR [edi+0xd0]
  4891c4:	d8 86 d0 00 00 00    	fadd   DWORD PTR [esi+0xd0]
  4891ca:	de f9                	fdivp  st(1),st
  4891cc:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  4891d0:	39 9c 24 70 03 00 00 	cmp    DWORD PTR [esp+0x370],ebx
  4891d7:	c7 44 24 3c 00 00 00 	mov    DWORD PTR [esp+0x3c],0x0
  4891de:	00 
  4891df:	89 9c 24 b8 00 00 00 	mov    DWORD PTR [esp+0xb8],ebx
  4891e6:	89 9c 24 bc 00 00 00 	mov    DWORD PTR [esp+0xbc],ebx
  4891ed:	89 9c 24 c0 00 00 00 	mov    DWORD PTR [esp+0xc0],ebx
  4891f4:	89 9c 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],ebx
  4891fb:	89 9c 24 a4 00 00 00 	mov    DWORD PTR [esp+0xa4],ebx
  489202:	89 9c 24 a8 00 00 00 	mov    DWORD PTR [esp+0xa8],ebx
  489209:	89 9c 24 c4 00 00 00 	mov    DWORD PTR [esp+0xc4],ebx
  489210:	89 9c 24 c8 00 00 00 	mov    DWORD PTR [esp+0xc8],ebx
  489217:	89 9c 24 cc 00 00 00 	mov    DWORD PTR [esp+0xcc],ebx
  48921e:	89 9c 24 94 00 00 00 	mov    DWORD PTR [esp+0x94],ebx
  489225:	89 9c 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],ebx
  48922c:	89 9c 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],ebx
  489233:	89 5c 24 40          	mov    DWORD PTR [esp+0x40],ebx
  489237:	0f 8e 3e 06 00 00    	jle    0x48987b
  48923d:	d9 44 24 58          	fld    DWORD PTR [esp+0x58]
  489241:	8b 94 24 d0 00 00 00 	mov    edx,DWORD PTR [esp+0xd0]
  489248:	d8 4c 24 60          	fmul   DWORD PTR [esp+0x60]
  48924c:	d9 44 24 54          	fld    DWORD PTR [esp+0x54]
  489250:	d8 4c 24 64          	fmul   DWORD PTR [esp+0x64]
  489254:	de e9                	fsubp  st(1),st
  489256:	d9 9c 24 00 02 00 00 	fstp   DWORD PTR [esp+0x200]
  48925d:	8b 84 24 00 02 00 00 	mov    eax,DWORD PTR [esp+0x200]
  489264:	d9 44 24 64          	fld    DWORD PTR [esp+0x64]
  489268:	89 84 24 9c 01 00 00 	mov    DWORD PTR [esp+0x19c],eax
  48926f:	d8 4c 24 50          	fmul   DWORD PTR [esp+0x50]
  489273:	d9 44 24 58          	fld    DWORD PTR [esp+0x58]
  489277:	d8 4c 24 5c          	fmul   DWORD PTR [esp+0x5c]
  48927b:	de e9                	fsubp  st(1),st
  48927d:	d9 9c 24 04 02 00 00 	fstp   DWORD PTR [esp+0x204]
  489284:	8b 84 24 04 02 00 00 	mov    eax,DWORD PTR [esp+0x204]
  48928b:	d9 44 24 54          	fld    DWORD PTR [esp+0x54]
  48928f:	89 84 24 a0 01 00 00 	mov    DWORD PTR [esp+0x1a0],eax
  489296:	d8 4c 24 5c          	fmul   DWORD PTR [esp+0x5c]
  48929a:	d9 44 24 60          	fld    DWORD PTR [esp+0x60]
  48929e:	d8 4c 24 50          	fmul   DWORD PTR [esp+0x50]
  4892a2:	de e9                	fsubp  st(1),st
  4892a4:	d9 9c 24 08 02 00 00 	fstp   DWORD PTR [esp+0x208]
  4892ab:	8b 84 24 08 02 00 00 	mov    eax,DWORD PTR [esp+0x208]
  4892b2:	d9 84 24 9c 01 00 00 	fld    DWORD PTR [esp+0x19c]
  4892b9:	89 84 24 a4 01 00 00 	mov    DWORD PTR [esp+0x1a4],eax
  4892c0:	d8 84 24 ac 00 00 00 	fadd   DWORD PTR [esp+0xac]
  4892c7:	d9 9c 24 14 01 00 00 	fstp   DWORD PTR [esp+0x114]
  4892ce:	d9 84 24 a0 01 00 00 	fld    DWORD PTR [esp+0x1a0]
  4892d5:	d8 84 24 b0 00 00 00 	fadd   DWORD PTR [esp+0xb0]
  4892dc:	d9 9c 24 18 01 00 00 	fstp   DWORD PTR [esp+0x118]
  4892e3:	d9 84 24 a4 01 00 00 	fld    DWORD PTR [esp+0x1a4]
  4892ea:	d8 84 24 b4 00 00 00 	fadd   DWORD PTR [esp+0xb4]
  4892f1:	d9 9c 24 1c 01 00 00 	fstp   DWORD PTR [esp+0x11c]
  4892f8:	d9 44 24 4c          	fld    DWORD PTR [esp+0x4c]
  4892fc:	d8 4c 24 70          	fmul   DWORD PTR [esp+0x70]
  489300:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  489304:	d8 4c 24 74          	fmul   DWORD PTR [esp+0x74]
  489308:	de e9                	fsubp  st(1),st
  48930a:	d9 9c 24 f4 01 00 00 	fstp   DWORD PTR [esp+0x1f4]
  489311:	8b 84 24 f4 01 00 00 	mov    eax,DWORD PTR [esp+0x1f4]
  489318:	d9 44 24 74          	fld    DWORD PTR [esp+0x74]
  48931c:	89 84 24 84 01 00 00 	mov    DWORD PTR [esp+0x184],eax
  489323:	d8 4c 24 44          	fmul   DWORD PTR [esp+0x44]
  489327:	d9 44 24 4c          	fld    DWORD PTR [esp+0x4c]
  48932b:	d8 4c 24 6c          	fmul   DWORD PTR [esp+0x6c]
  48932f:	de e9                	fsubp  st(1),st
  489331:	d9 9c 24 f8 01 00 00 	fstp   DWORD PTR [esp+0x1f8]
  489338:	8b 84 24 f8 01 00 00 	mov    eax,DWORD PTR [esp+0x1f8]
  48933f:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  489343:	89 84 24 88 01 00 00 	mov    DWORD PTR [esp+0x188],eax
  48934a:	d8 4c 24 6c          	fmul   DWORD PTR [esp+0x6c]
  48934e:	d9 44 24 70          	fld    DWORD PTR [esp+0x70]
  489352:	d8 4c 24 44          	fmul   DWORD PTR [esp+0x44]
  489356:	de e9                	fsubp  st(1),st
  489358:	d9 9c 24 fc 01 00 00 	fstp   DWORD PTR [esp+0x1fc]
  48935f:	8b 84 24 fc 01 00 00 	mov    eax,DWORD PTR [esp+0x1fc]
  489366:	d9 84 24 84 01 00 00 	fld    DWORD PTR [esp+0x184]
  48936d:	89 84 24 8c 01 00 00 	mov    DWORD PTR [esp+0x18c],eax
  489374:	d8 84 24 88 00 00 00 	fadd   DWORD PTR [esp+0x88]
  48937b:	d9 9c 24 08 01 00 00 	fstp   DWORD PTR [esp+0x108]
  489382:	d9 84 24 88 01 00 00 	fld    DWORD PTR [esp+0x188]
  489389:	d8 84 24 8c 00 00 00 	fadd   DWORD PTR [esp+0x8c]
  489390:	d9 9c 24 0c 01 00 00 	fstp   DWORD PTR [esp+0x10c]
  489397:	d9 84 24 8c 01 00 00 	fld    DWORD PTR [esp+0x18c]
  48939e:	d8 84 24 90 00 00 00 	fadd   DWORD PTR [esp+0x90]
  4893a5:	d9 9c 24 10 01 00 00 	fstp   DWORD PTR [esp+0x110]
  4893ac:	d9 84 24 14 01 00 00 	fld    DWORD PTR [esp+0x114]
  4893b3:	d8 a4 24 08 01 00 00 	fsub   DWORD PTR [esp+0x108]
  4893ba:	d9 94 24 20 01 00 00 	fst    DWORD PTR [esp+0x120]
  4893c1:	d9 84 24 18 01 00 00 	fld    DWORD PTR [esp+0x118]
  4893c8:	d8 a4 24 0c 01 00 00 	fsub   DWORD PTR [esp+0x10c]
  4893cf:	d9 94 24 44 01 00 00 	fst    DWORD PTR [esp+0x144]
  4893d6:	d9 84 24 1c 01 00 00 	fld    DWORD PTR [esp+0x11c]
  4893dd:	d8 a4 24 10 01 00 00 	fsub   DWORD PTR [esp+0x110]
  4893e4:	d9 54 24 78          	fst    DWORD PTR [esp+0x78]
  4893e8:	d9 9c 24 e0 02 00 00 	fstp   DWORD PTR [esp+0x2e0]
  4893ef:	d9 c9                	fxch   st(1)
  4893f1:	d8 4c 24 2c          	fmul   DWORD PTR [esp+0x2c]
  4893f5:	d9 9c 24 60 02 00 00 	fstp   DWORD PTR [esp+0x260]
  4893fc:	8b 84 24 60 02 00 00 	mov    eax,DWORD PTR [esp+0x260]
  489403:	89 84 24 48 02 00 00 	mov    DWORD PTR [esp+0x248],eax
  48940a:	d8 4c 24 2c          	fmul   DWORD PTR [esp+0x2c]
  48940e:	d9 84 24 e0 02 00 00 	fld    DWORD PTR [esp+0x2e0]
  489415:	d8 4c 24 2c          	fmul   DWORD PTR [esp+0x2c]
  489419:	d9 c1                	fld    st(1)
  48941b:	d9 9c 24 4c 02 00 00 	fstp   DWORD PTR [esp+0x24c]
  489422:	d9 94 24 50 02 00 00 	fst    DWORD PTR [esp+0x250]
  489429:	d9 84 24 60 02 00 00 	fld    DWORD PTR [esp+0x260]
  489430:	d8 4c 24 20          	fmul   DWORD PTR [esp+0x20]
  489434:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  489438:	d8 ca                	fmul   st,st(2)
  48943a:	de c1                	faddp  st(1),st
  48943c:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  489440:	d8 cb                	fmul   st,st(3)
  489442:	de c1                	faddp  st(1),st
  489444:	d9 5c 24 68          	fstp   DWORD PTR [esp+0x68]
  489448:	dd d8                	fstp   st(0)
  48944a:	dd d8                	fstp   st(0)
  48944c:	d9 44 24 68          	fld    DWORD PTR [esp+0x68]
  489450:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  489456:	df e0                	fnstsw ax
  489458:	f6 c4 01             	test   ah,0x1
  48945b:	0f 84 10 04 00 00    	je     0x489871
  489461:	d9 44 24 68          	fld    DWORD PTR [esp+0x68]
  489465:	8d 44 24 30          	lea    eax,[esp+0x30]
  489469:	d9 e0                	fchs
  48946b:	50                   	push   eax
  48946c:	d9 94 24 34 01 00 00 	fst    DWORD PTR [esp+0x134]
  489473:	8d 84 24 4c 02 00 00 	lea    eax,[esp+0x24c]
  48947a:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  48947e:	89 5c 24 34          	mov    DWORD PTR [esp+0x34],ebx
  489482:	d8 c9                	fmul   st,st(1)
  489484:	89 5c 24 38          	mov    DWORD PTR [esp+0x38],ebx
  489488:	89 5c 24 3c          	mov    DWORD PTR [esp+0x3c],ebx
  48948c:	d9 94 24 4c 01 00 00 	fst    DWORD PTR [esp+0x14c]
  489493:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  489497:	d8 ca                	fmul   st,st(2)
  489499:	d9 9c 24 50 01 00 00 	fstp   DWORD PTR [esp+0x150]
  4894a0:	8b 8c 24 50 01 00 00 	mov    ecx,DWORD PTR [esp+0x150]
  4894a7:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  4894ab:	89 8c 24 84 00 00 00 	mov    DWORD PTR [esp+0x84],ecx
  4894b2:	d8 ca                	fmul   st,st(2)
  4894b4:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  4894b8:	51                   	push   ecx
  4894b9:	8b 8c 24 74 03 00 00 	mov    ecx,DWORD PTR [esp+0x374]
  4894c0:	d9 9c 24 58 01 00 00 	fstp   DWORD PTR [esp+0x158]
  4894c7:	8b 94 24 58 01 00 00 	mov    edx,DWORD PTR [esp+0x158]
  4894ce:	89 94 24 8c 00 00 00 	mov    DWORD PTR [esp+0x8c],edx
  4894d5:	8b 54 24 70          	mov    edx,DWORD PTR [esp+0x70]
  4894d9:	d9 9c 24 84 00 00 00 	fstp   DWORD PTR [esp+0x84]
  4894e0:	52                   	push   edx
  4894e1:	50                   	push   eax
  4894e2:	dd d8                	fstp   st(0)
  4894e4:	83 c1 18             	add    ecx,0x18
  4894e7:	e8 04 f2 ff ff       	call   0x4886f0
  4894ec:	8b c8                	mov    ecx,eax
  4894ee:	39 5c 24 40          	cmp    DWORD PTR [esp+0x40],ebx
  4894f2:	0f 85 92 03 00 00    	jne    0x48988a
  4894f8:	d9 84 24 20 01 00 00 	fld    DWORD PTR [esp+0x120]
  4894ff:	8d 86 d8 00 00 00    	lea    eax,[esi+0xd8]
  489505:	d9 84 24 44 01 00 00 	fld    DWORD PTR [esp+0x144]
  48950c:	d9 44 24 78          	fld    DWORD PTR [esp+0x78]
  489510:	d8 4c 24 28          	fmul   DWORD PTR [esp+0x28]
  489514:	d9 c9                	fxch   st(1)
  489516:	d8 4c 24 24          	fmul   DWORD PTR [esp+0x24]
  48951a:	de c1                	faddp  st(1),st
  48951c:	d9 c9                	fxch   st(1)
  48951e:	d8 4c 24 20          	fmul   DWORD PTR [esp+0x20]
  489522:	de c1                	faddp  st(1),st
  489524:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  489528:	d8 c9                	fmul   st,st(1)
  48952a:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  48952e:	d8 ca                	fmul   st,st(2)
  489530:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  489534:	d8 cb                	fmul   st,st(3)
  489536:	d9 9c 24 c8 02 00 00 	fstp   DWORD PTR [esp+0x2c8]
  48953d:	8b 94 24 c8 02 00 00 	mov    edx,DWORD PTR [esp+0x2c8]
  489544:	89 94 24 ec 01 00 00 	mov    DWORD PTR [esp+0x1ec],edx
  48954b:	d9 c9                	fxch   st(1)
  48954d:	d9 9c 24 e4 01 00 00 	fstp   DWORD PTR [esp+0x1e4]
  489554:	8b ac 24 e4 01 00 00 	mov    ebp,DWORD PTR [esp+0x1e4]
  48955b:	8b d0                	mov    edx,eax
  48955d:	89 2a                	mov    DWORD PTR [edx],ebp
  48955f:	d9 9c 24 e8 01 00 00 	fstp   DWORD PTR [esp+0x1e8]
  489566:	8b ac 24 e8 01 00 00 	mov    ebp,DWORD PTR [esp+0x1e8]
  48956d:	89 6a 04             	mov    DWORD PTR [edx+0x4],ebp
  489570:	dd d8                	fstp   st(0)
  489572:	8b ac 24 ec 01 00 00 	mov    ebp,DWORD PTR [esp+0x1ec]
  489579:	d9 84 24 20 01 00 00 	fld    DWORD PTR [esp+0x120]
  489580:	89 6a 08             	mov    DWORD PTR [edx+0x8],ebp
  489583:	d8 20                	fsub   DWORD PTR [eax]
  489585:	8b 94 24 44 01 00 00 	mov    edx,DWORD PTR [esp+0x144]
  48958c:	89 94 24 28 02 00 00 	mov    DWORD PTR [esp+0x228],edx
  489593:	d9 84 24 28 02 00 00 	fld    DWORD PTR [esp+0x228]
  48959a:	d8 60 04             	fsub   DWORD PTR [eax+0x4]
  48959d:	8b 54 24 78          	mov    edx,DWORD PTR [esp+0x78]
  4895a1:	89 94 24 2c 02 00 00 	mov    DWORD PTR [esp+0x22c],edx
  4895a8:	d9 84 24 2c 02 00 00 	fld    DWORD PTR [esp+0x22c]
  4895af:	d8 60 08             	fsub   DWORD PTR [eax+0x8]
  4895b2:	8d 96 e4 00 00 00    	lea    edx,[esi+0xe4]
  4895b8:	89 8e 08 01 00 00    	mov    DWORD PTR [esi+0x108],ecx
  4895be:	d9 9c 24 8c 02 00 00 	fstp   DWORD PTR [esp+0x28c]
  4895c5:	8b 84 24 8c 02 00 00 	mov    eax,DWORD PTR [esp+0x28c]
  4895cc:	89 84 24 d4 01 00 00 	mov    DWORD PTR [esp+0x1d4],eax
  4895d3:	d9 c9                	fxch   st(1)
  4895d5:	d9 9c 24 cc 01 00 00 	fstp   DWORD PTR [esp+0x1cc]
  4895dc:	8b 84 24 cc 01 00 00 	mov    eax,DWORD PTR [esp+0x1cc]
  4895e3:	89 02                	mov    DWORD PTR [edx],eax
  4895e5:	d9 9c 24 d0 01 00 00 	fstp   DWORD PTR [esp+0x1d0]
  4895ec:	8b 84 24 d0 01 00 00 	mov    eax,DWORD PTR [esp+0x1d0]
  4895f3:	d9 86 cc 00 00 00    	fld    DWORD PTR [esi+0xcc]
  4895f9:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  4895fc:	8b 84 24 d4 01 00 00 	mov    eax,DWORD PTR [esp+0x1d4]
  489603:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  489609:	89 42 08             	mov    DWORD PTR [edx+0x8],eax
  48960c:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  489610:	8d 96 fc 00 00 00    	lea    edx,[esi+0xfc]
  489616:	89 02                	mov    DWORD PTR [edx],eax
  489618:	8b 44 24 34          	mov    eax,DWORD PTR [esp+0x34]
  48961c:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  48961f:	8b 44 24 38          	mov    eax,DWORD PTR [esp+0x38]
  489623:	89 42 08             	mov    DWORD PTR [edx+0x8],eax
  489626:	df e0                	fnstsw ax
  489628:	f6 c4 41             	test   ah,0x41
  48962b:	75 3c                	jne    0x489669
  48962d:	d9 84 24 30 01 00 00 	fld    DWORD PTR [esp+0x130]
  489634:	d8 9e cc 00 00 00    	fcomp  DWORD PTR [esi+0xcc]
  48963a:	df e0                	fnstsw ax
  48963c:	f6 c4 41             	test   ah,0x41
  48963f:	75 28                	jne    0x489669
  489641:	88 9e c8 00 00 00    	mov    BYTE PTR [esi+0xc8],bl
  489647:	d9 87 d0 00 00 00    	fld    DWORD PTR [edi+0xd0]
  48964d:	d8 8e d0 00 00 00    	fmul   DWORD PTR [esi+0xd0]
  489653:	88 5c 24 13          	mov    BYTE PTR [esp+0x13],bl
  489657:	d9 87 d0 00 00 00    	fld    DWORD PTR [edi+0xd0]
  48965d:	d8 86 d0 00 00 00    	fadd   DWORD PTR [esi+0xd0]
  489663:	de f9                	fdivp  st(1),st
  489665:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  489669:	d9 84 24 08 01 00 00 	fld    DWORD PTR [esp+0x108]
  489670:	8d 87 d8 00 00 00    	lea    eax,[edi+0xd8]
  489676:	d8 a4 24 14 01 00 00 	fsub   DWORD PTR [esp+0x114]
  48967d:	d9 94 24 6c 02 00 00 	fst    DWORD PTR [esp+0x26c]
  489684:	d9 84 24 0c 01 00 00 	fld    DWORD PTR [esp+0x10c]
  48968b:	d8 a4 24 18 01 00 00 	fsub   DWORD PTR [esp+0x118]
  489692:	d9 c0                	fld    st(0)
  489694:	d9 84 24 10 01 00 00 	fld    DWORD PTR [esp+0x110]
  48969b:	d8 a4 24 1c 01 00 00 	fsub   DWORD PTR [esp+0x11c]
  4896a2:	d9 54 24 78          	fst    DWORD PTR [esp+0x78]
  4896a6:	d8 4c 24 28          	fmul   DWORD PTR [esp+0x28]
  4896aa:	d9 c9                	fxch   st(1)
  4896ac:	d8 4c 24 24          	fmul   DWORD PTR [esp+0x24]
  4896b0:	de c1                	faddp  st(1),st
  4896b2:	d9 84 24 6c 02 00 00 	fld    DWORD PTR [esp+0x26c]
  4896b9:	d8 4c 24 20          	fmul   DWORD PTR [esp+0x20]
  4896bd:	de c1                	faddp  st(1),st
  4896bf:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  4896c3:	d8 c9                	fmul   st,st(1)
  4896c5:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  4896c9:	d8 ca                	fmul   st,st(2)
  4896cb:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  4896cf:	d8 cb                	fmul   st,st(3)
  4896d1:	d9 9c 24 a4 02 00 00 	fstp   DWORD PTR [esp+0x2a4]
  4896d8:	8b 94 24 a4 02 00 00 	mov    edx,DWORD PTR [esp+0x2a4]
  4896df:	89 94 24 98 01 00 00 	mov    DWORD PTR [esp+0x198],edx
  4896e6:	d9 c9                	fxch   st(1)
  4896e8:	d9 9c 24 90 01 00 00 	fstp   DWORD PTR [esp+0x190]
  4896ef:	8b ac 24 90 01 00 00 	mov    ebp,DWORD PTR [esp+0x190]
  4896f6:	8b d0                	mov    edx,eax
  4896f8:	d9 9c 24 94 01 00 00 	fstp   DWORD PTR [esp+0x194]
  4896ff:	89 2a                	mov    DWORD PTR [edx],ebp
  489701:	8b ac 24 94 01 00 00 	mov    ebp,DWORD PTR [esp+0x194]
  489708:	dd d8                	fstp   st(0)
  48970a:	89 6a 04             	mov    DWORD PTR [edx+0x4],ebp
  48970d:	8b ac 24 98 01 00 00 	mov    ebp,DWORD PTR [esp+0x198]
  489714:	d9 c9                	fxch   st(1)
  489716:	d9 9c 24 0c 02 00 00 	fstp   DWORD PTR [esp+0x20c]
  48971d:	89 6a 08             	mov    DWORD PTR [edx+0x8],ebp
  489720:	8d 97 e4 00 00 00    	lea    edx,[edi+0xe4]
  489726:	d9 9c 24 10 02 00 00 	fstp   DWORD PTR [esp+0x210]
  48972d:	d9 44 24 78          	fld    DWORD PTR [esp+0x78]
  489731:	d9 84 24 0c 02 00 00 	fld    DWORD PTR [esp+0x20c]
  489738:	d8 20                	fsub   DWORD PTR [eax]
  48973a:	d9 84 24 10 02 00 00 	fld    DWORD PTR [esp+0x210]
  489741:	d8 60 04             	fsub   DWORD PTR [eax+0x4]
  489744:	d9 ca                	fxch   st(2)
  489746:	d8 60 08             	fsub   DWORD PTR [eax+0x8]
  489749:	89 8f 08 01 00 00    	mov    DWORD PTR [edi+0x108],ecx
  48974f:	d9 9c 24 d4 02 00 00 	fstp   DWORD PTR [esp+0x2d4]
  489756:	8b 84 24 d4 02 00 00 	mov    eax,DWORD PTR [esp+0x2d4]
  48975d:	89 84 24 b0 01 00 00 	mov    DWORD PTR [esp+0x1b0],eax
  489764:	d9 9c 24 a8 01 00 00 	fstp   DWORD PTR [esp+0x1a8]
  48976b:	8b 84 24 a8 01 00 00 	mov    eax,DWORD PTR [esp+0x1a8]
  489772:	89 02                	mov    DWORD PTR [edx],eax
  489774:	d9 9c 24 ac 01 00 00 	fstp   DWORD PTR [esp+0x1ac]
  48977b:	8b 84 24 ac 01 00 00 	mov    eax,DWORD PTR [esp+0x1ac]
  489782:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  489786:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  489789:	d8 0d a8 0d 89 00    	fmul   DWORD PTR ds:0x890da8
  48978f:	8b 84 24 b0 01 00 00 	mov    eax,DWORD PTR [esp+0x1b0]
  489796:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  48979a:	89 42 08             	mov    DWORD PTR [edx+0x8],eax
  48979d:	d8 0d a8 0d 89 00    	fmul   DWORD PTR ds:0x890da8
  4897a3:	8d 97 fc 00 00 00    	lea    edx,[edi+0xfc]
  4897a9:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  4897ad:	d8 0d a8 0d 89 00    	fmul   DWORD PTR ds:0x890da8
  4897b3:	d9 9c 24 bc 02 00 00 	fstp   DWORD PTR [esp+0x2bc]
  4897ba:	8b 8c 24 bc 02 00 00 	mov    ecx,DWORD PTR [esp+0x2bc]
  4897c1:	d9 c9                	fxch   st(1)
  4897c3:	89 8c 24 c8 01 00 00 	mov    DWORD PTR [esp+0x1c8],ecx
  4897ca:	d9 9c 24 c0 01 00 00 	fstp   DWORD PTR [esp+0x1c0]
  4897d1:	8b 84 24 c0 01 00 00 	mov    eax,DWORD PTR [esp+0x1c0]
  4897d8:	89 02                	mov    DWORD PTR [edx],eax
  4897da:	8b 84 24 c8 01 00 00 	mov    eax,DWORD PTR [esp+0x1c8]
  4897e1:	d9 9c 24 c4 01 00 00 	fstp   DWORD PTR [esp+0x1c4]
  4897e8:	8b 8c 24 c4 01 00 00 	mov    ecx,DWORD PTR [esp+0x1c4]
  4897ef:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  4897f2:	d9 87 cc 00 00 00    	fld    DWORD PTR [edi+0xcc]
  4897f8:	89 42 08             	mov    DWORD PTR [edx+0x8],eax
  4897fb:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  489801:	df e0                	fnstsw ax
  489803:	f6 c4 41             	test   ah,0x41
  489806:	75 3c                	jne    0x489844
  489808:	d9 84 24 30 01 00 00 	fld    DWORD PTR [esp+0x130]
  48980f:	d8 9f cc 00 00 00    	fcomp  DWORD PTR [edi+0xcc]
  489815:	df e0                	fnstsw ax
  489817:	f6 c4 41             	test   ah,0x41
  48981a:	75 28                	jne    0x489844
  48981c:	d9 87 d0 00 00 00    	fld    DWORD PTR [edi+0xd0]
  489822:	88 9f c8 00 00 00    	mov    BYTE PTR [edi+0xc8],bl
  489828:	d8 8e d0 00 00 00    	fmul   DWORD PTR [esi+0xd0]
  48982e:	88 5c 24 12          	mov    BYTE PTR [esp+0x12],bl
  489832:	d9 87 d0 00 00 00    	fld    DWORD PTR [edi+0xd0]
  489838:	d8 86 d0 00 00 00    	fadd   DWORD PTR [esi+0xd0]
  48983e:	de f9                	fdivp  st(1),st
  489840:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  489844:	8b ac 24 40 01 00 00 	mov    ebp,DWORD PTR [esp+0x140]
  48984b:	8b 44 24 40          	mov    eax,DWORD PTR [esp+0x40]
  48984f:	8b                   	.byte 0x8b
