
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00643000 <.text+0x242000>:
  643000:	66 85 c0             	test   ax,ax
  643003:	75 66                	jne    0x64306b
  643005:	8b 56 08             	mov    edx,DWORD PTR [esi+0x8]
  643008:	33 c0                	xor    eax,eax
  64300a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  643010:	8b 0c 85 18 54 8a 00 	mov    ecx,DWORD PTR [eax*4+0x8a5418]
  643017:	3b ca                	cmp    ecx,edx
  643019:	74 40                	je     0x64305b
  64301b:	1b c9                	sbb    ecx,ecx
  64301d:	f7 d9                	neg    ecx
  64301f:	8d 44 41 01          	lea    eax,[ecx+eax*2+0x1]
  643023:	3d a1 00 00 00       	cmp    eax,0xa1
  643028:	72 e6                	jb     0x643010
  64302a:	33 c0                	xor    eax,eax
  64302c:	8b 56 0c             	mov    edx,DWORD PTR [esi+0xc]
  64302f:	52                   	push   edx
  643030:	ff d0                	call   eax
  643032:	33 c0                	xor    eax,eax
  643034:	66 8b 46 14          	mov    ax,WORD PTR [esi+0x14]
  643038:	83 c4 04             	add    esp,0x4
  64303b:	66 85 c0             	test   ax,ax
  64303e:	74 30                	je     0x643070
  643040:	48                   	dec    eax
  643041:	66 85 c0             	test   ax,ax
  643044:	66 89 46 14          	mov    WORD PTR [esi+0x14],ax
  643048:	75 26                	jne    0x643070
  64304a:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  64304d:	8b 3e                	mov    edi,DWORD PTR [esi]
  64304f:	50                   	push   eax
  643050:	8b cb                	mov    ecx,ebx
  643052:	e8 09 ff ff ff       	call   0x642f60
  643057:	8b f7                	mov    esi,edi
  643059:	eb 17                	jmp    0x643072
  64305b:	3d a1 00 00 00       	cmp    eax,0xa1
  643060:	73 c8                	jae    0x64302a
  643062:	8b 04 85 40 5f 8f 00 	mov    eax,DWORD PTR [eax*4+0x8f5f40]
  643069:	eb c1                	jmp    0x64302c
  64306b:	48                   	dec    eax
  64306c:	66 89 46 12          	mov    WORD PTR [esi+0x12],ax
  643070:	8b 36                	mov    esi,DWORD PTR [esi]
  643072:	8b 4c ab 08          	mov    ecx,DWORD PTR [ebx+ebp*4+0x8]
  643076:	3b 71 04             	cmp    esi,DWORD PTR [ecx+0x4]
  643079:	0f 85 71 ff ff ff    	jne    0x642ff0
  64307f:	5f                   	pop    edi
  643080:	5e                   	pop    esi
  643081:	5d                   	pop    ebp
  643082:	5b                   	pop    ebx
  643083:	c2 08 00             	ret    0x8
  643086:	cc                   	int3
  643087:	cc                   	int3
  643088:	cc                   	int3
  643089:	cc                   	int3
  64308a:	cc                   	int3
  64308b:	cc                   	int3
  64308c:	cc                   	int3
  64308d:	cc                   	int3
  64308e:	cc                   	int3
  64308f:	cc                   	int3
  643090:	c7 44 24 04 00 00 00 	mov    DWORD PTR [esp+0x4],0x0
  643097:	00 
  643098:	e9 33 ff ff ff       	jmp    0x642fd0
  64309d:	cc                   	int3
  64309e:	cc                   	int3
  64309f:	cc                   	int3
  6430a0:	c7 44 24 04 00 00 00 	mov    DWORD PTR [esp+0x4],0x0
  6430a7:	00 
  6430a8:	e9 23 ff ff ff       	jmp    0x642fd0
  6430ad:	cc                   	int3
  6430ae:	cc                   	int3
  6430af:	cc                   	int3
  6430b0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  6430b4:	83 e2 01             	and    edx,0x1
  6430b7:	89 54 24 04          	mov    DWORD PTR [esp+0x4],edx
  6430bb:	e9 10 ff ff ff       	jmp    0x642fd0
  6430c0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  6430c4:	83 e2 03             	and    edx,0x3
  6430c7:	89 54 24 04          	mov    DWORD PTR [esp+0x4],edx
  6430cb:	e9 00 ff ff ff       	jmp    0x642fd0
  6430d0:	83 ec 08             	sub    esp,0x8
  6430d3:	55                   	push   ebp
  6430d4:	8b e9                	mov    ebp,ecx
  6430d6:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  6430d9:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  6430df:	50                   	push   eax
  6430e0:	e8 2b 70 08 00       	call   0x6ca110
  6430e5:	85 c0                	test   eax,eax
  6430e7:	0f 84 fa 03 00 00    	je     0x6434e7
  6430ed:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  6430f0:	8b cd                	mov    ecx,ebp
  6430f2:	ff 52 0c             	call   DWORD PTR [edx+0xc]
  6430f5:	84 c0                	test   al,al
  6430f7:	0f 84 ea 03 00 00    	je     0x6434e7
  6430fd:	53                   	push   ebx
  6430fe:	56                   	push   esi
  6430ff:	8b 74 24 18          	mov    esi,DWORD PTR [esp+0x18]
  643103:	8b 06                	mov    eax,DWORD PTR [esi]
  643105:	57                   	push   edi
  643106:	8b ce                	mov    ecx,esi
  643108:	ff 50 14             	call   DWORD PTR [eax+0x14]
  64310b:	8b 0d 78 c6 92 00    	mov    ecx,DWORD PTR ds:0x92c678
  643111:	8b f8                	mov    edi,eax
  643113:	33 db                	xor    ebx,ebx
  643115:	33 c0                	xor    eax,eax
  643117:	3b cb                	cmp    ecx,ebx
  643119:	74 0d                	je     0x643128
  64311b:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  64311e:	68 e0 00 62 00       	push   0x6200e0
  643123:	e8 c8 28 f9 ff       	call   0x5d59f0
  643128:	38 5f 04             	cmp    BYTE PTR [edi+0x4],bl
  64312b:	0f 84 ac 03 00 00    	je     0x6434dd
  643131:	3b c3                	cmp    eax,ebx
  643133:	0f 84 a4 03 00 00    	je     0x6434dd
  643139:	8b 10                	mov    edx,DWORD PTR [eax]
  64313b:	8b c8                	mov    ecx,eax
  64313d:	ff 52 08             	call   DWORD PTR [edx+0x8]
  643140:	84 c0                	test   al,al
  643142:	0f 85 95 03 00 00    	jne    0x6434dd
  643148:	8b 06                	mov    eax,DWORD PTR [esi]
  64314a:	8b ce                	mov    ecx,esi
  64314c:	ff 50 04             	call   DWORD PTR [eax+0x4]
  64314f:	3b c3                	cmp    eax,ebx
  643151:	0f 84 86 03 00 00    	je     0x6434dd
  643157:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  64315b:	51                   	push   ecx
  64315c:	8b c8                	mov    ecx,eax
  64315e:	89 5c 24 20          	mov    DWORD PTR [esp+0x20],ebx
  643162:	e8 d9 ae dc ff       	call   0x40e040
  643167:	8b 7c 24 1c          	mov    edi,DWORD PTR [esp+0x1c]
  64316b:	3b fb                	cmp    edi,ebx
  64316d:	0f 84 6a 03 00 00    	je     0x6434dd
  643173:	8d 54 24 1c          	lea    edx,[esp+0x1c]
  643177:	52                   	push   edx
  643178:	8b cf                	mov    ecx,edi
  64317a:	89 5c 24 20          	mov    DWORD PTR [esp+0x20],ebx
  64317e:	e8 5d b3 dc ff       	call   0x40e4e0
  643183:	8b 74 24 1c          	mov    esi,DWORD PTR [esp+0x1c]
  643187:	3b f3                	cmp    esi,ebx
  643189:	0f 84 4e 03 00 00    	je     0x6434dd
  64318f:	8b 07                	mov    eax,DWORD PTR [edi]
  643191:	8b cf                	mov    ecx,edi
  643193:	ff 90 90 00 00 00    	call   DWORD PTR [eax+0x90]
  643199:	d9 54 24 1c          	fst    DWORD PTR [esp+0x1c]
  64319d:	d8 0d a8 0e 89 00    	fmul   DWORD PTR ds:0x890ea8
  6431a3:	d8 15 68 09 89 00    	fcom   DWORD PTR ds:0x890968
  6431a9:	df e0                	fnstsw ax
  6431ab:	f6 c4 05             	test   ah,0x5
  6431ae:	7a 02                	jp     0x6431b2
  6431b0:	d9 e0                	fchs
  6431b2:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  6431b6:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  6431ba:	51                   	push   ecx
  6431bb:	68 00 00 80 3f       	push   0x3f800000
  6431c0:	e8 5b ee db ff       	call   0x402020
  6431c5:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  6431c9:	83 c4 08             	add    esp,0x8
  6431cc:	e8 7f 2f e9 ff       	call   0x4d6150
  6431d1:	84 c0                	test   al,al
  6431d3:	74 11                	je     0x6431e6
  6431d5:	8b 55 18             	mov    edx,DWORD PTR [ebp+0x18]
  6431d8:	68 54 1e 00 00       	push   0x1e54
  6431dd:	68 54 1e 00 00       	push   0x1e54
  6431e2:	53                   	push   ebx
  6431e3:	52                   	push   edx
  6431e4:	eb 1a                	jmp    0x643200
  6431e6:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  6431ea:	68 c9 0d 00 00       	push   0xdc9
  6431ef:	d8 0d e4 7d 8a 00    	fmul   DWORD PTR ds:0x8a7de4
  6431f5:	e8 86 19 18 00       	call   0x7c4b80
  6431fa:	50                   	push   eax
  6431fb:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  6431fe:	53                   	push   ebx
  6431ff:	50                   	push   eax
  643200:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643206:	e8 75 54 09 00       	call   0x6d8680
  64320b:	8b 16                	mov    edx,DWORD PTR [esi]
  64320d:	53                   	push   ebx
  64320e:	8b ce                	mov    ecx,esi
  643210:	ff 52 38             	call   DWORD PTR [edx+0x38]
  643213:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  643217:	8b 06                	mov    eax,DWORD PTR [esi]
  643219:	6a 01                	push   0x1
  64321b:	8b ce                	mov    ecx,esi
  64321d:	ff 50 38             	call   DWORD PTR [eax+0x38]
  643220:	d8 44 24 10          	fadd   DWORD PTR [esp+0x10]
  643224:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  643228:	d9 e1                	fabs
  64322a:	d8 1d 6c 09 89 00    	fcomp  DWORD PTR ds:0x89096c
  643230:	df e0                	fnstsw ax
  643232:	f6 c4 41             	test   ah,0x41
  643235:	75 22                	jne    0x643259
  643237:	d8 0d c8 0f 89 00    	fmul   DWORD PTR ds:0x890fc8
  64323d:	68 00 00 7f 43       	push   0x437f0000
  643242:	68 00 00 7f c3       	push   0xc37f0000
  643247:	51                   	push   ecx
  643248:	d9 1c 24             	fstp   DWORD PTR [esp]
  64324b:	e8 20 eb db ff       	call   0x401d70
  643250:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  643254:	83 c4 0c             	add    esp,0xc
  643257:	eb 0a                	jmp    0x643263
  643259:	dd d8                	fstp   st(0)
  64325b:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  643262:	00 
  643263:	53                   	push   ebx
  643264:	e8 97 1f de ff       	call   0x425200
  643269:	83 c4 04             	add    esp,0x4
  64326c:	3b c3                	cmp    eax,ebx
  64326e:	74 2c                	je     0x64329c
  643270:	8b 10                	mov    edx,DWORD PTR [eax]
  643272:	8b c8                	mov    ecx,eax
  643274:	ff 52 40             	call   DWORD PTR [edx+0x40]
  643277:	84 c0                	test   al,al
  643279:	74 21                	je     0x64329c
  64327b:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  64327e:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643284:	6a 02                	push   0x2
  643286:	50                   	push   eax
  643287:	e8 a4 6e 08 00       	call   0x6ca130
  64328c:	85 c0                	test   eax,eax
  64328e:	75 59                	jne    0x6432e9
  643290:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  643294:	d8 0d e0 7d 8a 00    	fmul   DWORD PTR ds:0x8a7de0
  64329a:	eb 33                	jmp    0x6432cf
  64329c:	e8 af 2e e9 ff       	call   0x4d6150
  6432a1:	84 c0                	test   al,al
  6432a3:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  6432a9:	74 0b                	je     0x6432b6
  6432ab:	8b 55 18             	mov    edx,DWORD PTR [ebp+0x18]
  6432ae:	52                   	push   edx
  6432af:	e8 dc e0 09 00       	call   0x6e1390
  6432b4:	eb 33                	jmp    0x6432e9
  6432b6:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  6432b9:	6a 02                	push   0x2
  6432bb:	50                   	push   eax
  6432bc:	e8 6f 6e 08 00       	call   0x6ca130
  6432c1:	85 c0                	test   eax,eax
  6432c3:	75 24                	jne    0x6432e9
  6432c5:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  6432c9:	d8 0d 68 7a 8a 00    	fmul   DWORD PTR ds:0x8a7a68
  6432cf:	68 0e 01 00 00       	push   0x10e
  6432d4:	e8 a7 18 18 00       	call   0x7c4b80
  6432d9:	8b 4d 18             	mov    ecx,DWORD PTR [ebp+0x18]
  6432dc:	50                   	push   eax
  6432dd:	51                   	push   ecx
  6432de:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  6432e4:	e8 77 57 09 00       	call   0x6d8a60
  6432e9:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  6432ef:	d8 64 24 14          	fsub   DWORD PTR [esp+0x14]
  6432f3:	d8 0d e4 7d 8a 00    	fmul   DWORD PTR ds:0x8a7de4
  6432f9:	e8 82 18 18 00       	call   0x7c4b80
  6432fe:	8b 55 18             	mov    edx,DWORD PTR [ebp+0x18]
  643301:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643307:	50                   	push   eax
  643308:	52                   	push   edx
  643309:	e8 92 57 09 00       	call   0x6d8aa0
  64330e:	8b 06                	mov    eax,DWORD PTR [esi]
  643310:	53                   	push   ebx
  643311:	8b ce                	mov    ecx,esi
  643313:	ff 50 24             	call   DWORD PTR [eax+0x24]
  643316:	84 c0                	test   al,al
  643318:	75 33                	jne    0x64334d
  64331a:	8b 16                	mov    edx,DWORD PTR [esi]
  64331c:	6a 01                	push   0x1
  64331e:	8b ce                	mov    ecx,esi
  643320:	ff 52 24             	call   DWORD PTR [edx+0x24]
  643323:	84 c0                	test   al,al
  643325:	75 26                	jne    0x64334d
  643327:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  64332a:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643330:	6a 09                	push   0x9
  643332:	50                   	push   eax
  643333:	e8 d8 51 09 00       	call   0x6d8510
  643338:	85 c0                	test   eax,eax
  64333a:	75 35                	jne    0x643371
  64333c:	8b 4d 18             	mov    ecx,DWORD PTR [ebp+0x18]
  64333f:	51                   	push   ecx
  643340:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643346:	e8 15 e2 09 00       	call   0x6e1560
  64334b:	eb 24                	jmp    0x643371
  64334d:	8b 55 18             	mov    edx,DWORD PTR [ebp+0x18]
  643350:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643356:	6a 09                	push   0x9
  643358:	52                   	push   edx
  643359:	e8 b2 51 09 00       	call   0x6d8510
  64335e:	85 c0                	test   eax,eax
  643360:	74 0f                	je     0x643371
  643362:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  643365:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  64336b:	50                   	push   eax
  64336c:	e8 7f e3 09 00       	call   0x6e16f0
  643371:	8b 4d 18             	mov    ecx,DWORD PTR [ebp+0x18]
  643374:	c1 e1 02             	shl    ecx,0x2
  643377:	d9 81 40 0e 92 00    	fld    DWORD PTR [ecx+0x920e40]
  64337d:	d8 64 24 1c          	fsub   DWORD PTR [esp+0x1c]
  643381:	d9 54 24 10          	fst    DWORD PTR [esp+0x10]
  643385:	d9 e1                	fabs
  643387:	d8 1d 98 0e 89 00    	fcomp  DWORD PTR ds:0x890e98
  64338d:	df e0                	fnstsw ax
  64338f:	f6 c4 41             	test   ah,0x41
  643392:	75 2b                	jne    0x6433bf
  643394:	db 05 e8 5a 92 00    	fild   DWORD PTR ds:0x925ae8
  64339a:	d8 0d 84 09 89 00    	fmul   DWORD PTR ds:0x890984
  6433a0:	d9 c0                	fld    st(0)
  6433a2:	d8 a1 38 0e 92 00    	fsub   DWORD PTR [ecx+0x920e38]
  6433a8:	d8 15 68 09 89 00    	fcom   DWORD PTR ds:0x890968
  6433ae:	df e0                	fnstsw ax
  6433b0:	f6 c4 05             	test   ah,0x5
  6433b3:	7a 22                	jp     0x6433d7
  6433b5:	dd d8                	fstp   st(0)
  6433b7:	89 99 38 0e 92 00    	mov    DWORD PTR [ecx+0x920e38],ebx
  6433bd:	dd d8                	fstp   st(0)
  6433bf:	8b 06                	mov    eax,DWORD PTR [esi]
  6433c1:	53                   	push   ebx
  6433c2:	8b ce                	mov    ecx,esi
  6433c4:	ff 50 24             	call   DWORD PTR [eax+0x24]
  6433c7:	84 c0                	test   al,al
  6433c9:	74 61                	je     0x64342c
  6433cb:	8b 16                	mov    edx,DWORD PTR [esi]
  6433cd:	53                   	push   ebx
  6433ce:	8b ce                	mov    ecx,esi
  6433d0:	ff 52 44             	call   DWORD PTR [edx+0x44]
  6433d3:	8b d8                	mov    ebx,eax
  6433d5:	eb 5a                	jmp    0x643431
  6433d7:	d8 1d ec 10 89 00    	fcomp  DWORD PTR ds:0x8910ec
  6433dd:	df e0                	fnstsw ax
  6433df:	f6 c4 01             	test   ah,0x1
  6433e2:	75 d9                	jne    0x6433bd
  6433e4:	8b 4d 18             	mov    ecx,DWORD PTR [ebp+0x18]
  6433e7:	d9 1c 8d 38 0e 92 00 	fstp   DWORD PTR [ecx*4+0x920e38]
  6433ee:	51                   	push   ecx
  6433ef:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  6433f3:	d8 25 98 0e 89 00    	fsub   DWORD PTR ds:0x890e98
  6433f9:	d8 0d dc 7d 8a 00    	fmul   DWORD PTR ds:0x8a7ddc
  6433ff:	d9 1c 24             	fstp   DWORD PTR [esp]
  643402:	68 00 00 80 3f       	push   0x3f800000
  643407:	e8 14 ec db ff       	call   0x402020
  64340c:	d8 0d 74 76 89 00    	fmul   DWORD PTR ds:0x897674
  643412:	83 c4 08             	add    esp,0x8
  643415:	e8 66 17 18 00       	call   0x7c4b80
  64341a:	8b 55 18             	mov    edx,DWORD PTR [ebp+0x18]
  64341d:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  643423:	50                   	push   eax
  643424:	52                   	push   edx
  643425:	e8 d6 93 09 00       	call   0x6dc800
  64342a:	eb 93                	jmp    0x6433bf
  64342c:	bb 80 8e 98 00       	mov    ebx,0x988e80
  643431:	8b 06                	mov    eax,DWORD PTR [esi]
  643433:	6a 01                	push   0x1
  643435:	8b ce                	mov    ecx,esi
  643437:	ff 50 24             	call   DWORD PTR [eax+0x24]
  64343a:	84 c0                	test   al,al
  64343c:	74 0d                	je     0x64344b
  64343e:	8b 16                	mov    edx,DWORD PTR [esi]
  643440:	6a 01                	push   0x1
  643442:	8b ce                	mov    ecx,esi
  643444:	ff 52 44             	call   DWORD PTR [edx+0x44]
  643447:	8b f0                	mov    esi,eax
  643449:	eb 05                	jmp    0x643450
  64344b:	be 80 8e 98 00       	mov    esi,0x988e80
  643450:	8b cb                	mov    ecx,ebx
  643452:	e8 a9 70 fe ff       	call   0x62a500
  643457:	8b 38                	mov    edi,DWORD PTR [eax]
  643459:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  64345c:	8b 73 08             	mov    esi,DWORD PTR [ebx+0x8]
  64345f:	0f b6 91 fa 00 00 00 	movzx  edx,BYTE PTR [ecx+0xfa]
  643466:	0f b6 86 fa 00 00 00 	movzx  eax,BYTE PTR [esi+0xfa]
  64346d:	0f b7 89 f8 00 00 00 	movzx  ecx,WORD PTR [ecx+0xf8]
  643474:	03 c2                	add    eax,edx
  643476:	99                   	cdq
  643477:	2b c2                	sub    eax,edx
  643479:	d1 f8                	sar    eax,1
  64347b:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  64347f:	0f b7 86 f8 00 00 00 	movzx  eax,WORD PTR [esi+0xf8]
  643486:	03 c1                	add    eax,ecx
  643488:	99                   	cdq
  643489:	2b c2                	sub    eax,edx
  64348b:	d1 f8                	sar    eax,1
  64348d:	83 ff 02             	cmp    edi,0x2
  643490:	75 04                	jne    0x643496
  643492:	8b f7                	mov    esi,edi
  643494:	eb 0a                	jmp    0x6434a0
  643496:	33 d2                	xor    edx,edx
  643498:	83 ff 01             	cmp    edi,0x1
  64349b:	0f 94 c2             	sete   dl
  64349e:	8b f2                	mov    esi,edx
  6434a0:	db 44 24 10          	fild   DWORD PTR [esp+0x10]
  6434a4:	50                   	push   eax
  6434a5:	d8 4c 24 18          	fmul   DWORD PTR [esp+0x18]
  6434a9:	d8 0d 68 7a 8a 00    	fmul   DWORD PTR ds:0x8a7a68
  6434af:	e8 cc 16 18 00       	call   0x7c4b80
  6434b4:	8b 0d c4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203c4
  6434ba:	50                   	push   eax
  6434bb:	8b 45 18             	mov    eax,DWORD PTR [ebp+0x18]
  6434be:	56                   	push   esi
  6434bf:	50                   	push   eax
  6434c0:	e8 db 98 09 00       	call   0x6dcda0
  6434c5:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  6434c9:	8b 4d 18             	mov    ecx,DWORD PTR [ebp+0x18]
  6434cc:	5f                   	pop    edi
  6434cd:	d9 1c 8d 40 0e 92 00 	fstp   DWORD PTR [ecx*4+0x920e40]
  6434d4:	5e                   	pop    esi
  6434d5:	5b                   	pop    ebx
  6434d6:	5d                   	pop    ebp
  6434d7:	83 c4 08             	add    esp,0x8
  6434da:	c2 04 00             	ret    0x4
  6434dd:	8b cd                	mov    ecx,ebp
  6434df:	e8 0c 19 ff ff       	call   0x634df0
  6434e4:	5f                   	pop    edi
  6434e5:	5e                   	pop    esi
  6434e6:	5b                   	pop    ebx
  6434e7:	5d                   	pop    ebp
  6434e8:	83 c4 08             	add    esp,0x8
  6434eb:	c2 04 00             	ret    0x4
  6434ee:	cc                   	int3
  6434ef:	cc                   	int3
  6434f0:	6a ff                	push   0xffffffff
  6434f2:	68 98 9b 87 00       	push   0x879b98
  6434f7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6434fd:	50                   	push   eax
  6434fe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  643505:	51                   	push   ecx
  643506:	56                   	push   esi
  643507:	8b f1                	mov    esi,ecx
  643509:	57                   	push   edi
  64350a:	89 74 24 08          	mov    DWORD PTR [esp+0x8],esi
  64350e:	c7 06 48 7d 8a 00    	mov    DWORD PTR [esi],0x8a7d48
  643514:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  643517:	33 ff                	xor    edi,edi
  643519:	3b c7                	cmp    eax,edi
  64351b:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  64351f:	7e 09                	jle    0x64352a
  643521:	8b c8                	mov    ecx,eax
  643523:	49                   	dec    ecx
  643524:	48                   	dec    eax
  643525:	75 fc                	jne    0x643523
  643527:	89 4e 0c             	mov    DWORD PTR [esi+0xc],ecx
  64352a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  64352d:	3b c7                	cmp    eax,edi
  64352f:	74 16                	je     0x643547
  643531:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  643534:	51                   	push   ecx
  643535:	50                   	push   eax
  643536:	8b ce                	mov    ecx,esi
  643538:	ff 15 50 7d 8a 00    	call   DWORD PTR ds:0x8a7d50
  64353e:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  643541:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  643544:	89 7e 0c             	mov    DWORD PTR [esi+0xc],edi
  643547:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  64354b:	c7 06 84 7a 8a 00    	mov    DWORD PTR [esi],0x8a7a84
  643551:	5f                   	pop    edi
  643552:	5e                   	pop    esi
  643553:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  64355a:	83 c4 10             	add    esp,0x10
  64355d:	c3                   	ret
  64355e:	cc                   	int3
  64355f:	cc                   	int3
  643560:	8b 01                	mov    eax,DWORD PTR [ecx]
  643562:	8b 0d b4 0e 92 00    	mov    ecx,DWORD PTR ds:0x920eb4
  643568:	50                   	push   eax
  643569:	a1 ac 0e 92 00       	mov    eax,ds:0x920eac
  64356e:	8d 14 c8             	lea    edx,[eax+ecx*8]
  643571:	52                   	push   edx
  643572:	50                   	push   eax
  643573:	e8 78 1c f9 ff       	call   0x5d51f0
  643578:	83 c4 0c             	add    esp,0xc
  64357b:	8d 48 08             	lea    ecx,[eax+0x8]
  64357e:	51                   	push   ecx
  64357f:	50                   	push   eax
  643580:	b9 a8 0e 92 00       	mov    ecx,0x920ea8
  643585:	e8 a6 8b dd ff       	call   0x41c130
  64358a:	c3                   	ret
  64358b:	cc                   	int3
  64358c:	cc                   	int3
  64358d:	cc                   	int3
  64358e:	cc                   	int3
  64358f:	cc                   	int3
  643590:	6a ff                	push   0xffffffff
  643592:	68 b8 9b 87 00       	push   0x879bb8
  643597:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  64359d:	50                   	push   eax
  64359e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6435a5:	51                   	push   ecx
  6435a6:	56                   	push   esi
  6435a7:	8b f1                	mov    esi,ecx
  6435a9:	57                   	push   edi
  6435aa:	89 74 24 08          	mov    DWORD PTR [esp+0x8],esi
  6435ae:	c7 06 60 7d 8a 00    	mov    DWORD PTR [esi],0x8a7d60
  6435b4:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  6435b7:	33 ff                	xor    edi,edi
  6435b9:	3b c7                	cmp    eax,edi
  6435bb:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  6435bf:	7e 09                	jle    0x6435ca
  6435c1:	8b c8                	mov    ecx,eax
  6435c3:	49                   	dec    ecx
  6435c4:	48                   	dec    eax
  6435c5:	75 fc                	jne    0x6435c3
  6435c7:	89 4e 0c             	mov    DWORD PTR [esi+0xc],ecx
  6435ca:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6435cd:	3b c7                	cmp    eax,edi
  6435cf:	74 16                	je     0x6435e7
  6435d1:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  6435d4:	51                   	push   ecx
  6435d5:	50                   	push   eax
  6435d6:	8b ce                	mov    ecx,esi
  6435d8:	ff 15 68 7d 8a 00    	call   DWORD PTR ds:0x8a7d68
  6435de:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  6435e1:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  6435e4:	89 7e 0c             	mov    DWORD PTR [esi+0xc],edi
  6435e7:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  6435eb:	c7 06 6c 7a 8a 00    	mov    DWORD PTR [esi],0x8a7a6c
  6435f1:	5f                   	pop    edi
  6435f2:	5e                   	pop    esi
  6435f3:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6435fa:	83 c4 10             	add    esp,0x10
  6435fd:	c3                   	ret
  6435fe:	cc                   	int3
  6435ff:	cc                   	int3
  643600:	51                   	push   ecx
  643601:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  643604:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  643607:	53                   	push   ebx
  643608:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  64360b:	84 db                	test   bl,bl
  64360d:	56                   	push   esi
  64360e:	57                   	push   edi
  64360f:	8b 7c 24 18          	mov    edi,DWORD PTR [esp+0x18]
  643613:	75 17                	jne    0x64362c
  643615:	8b 37                	mov    esi,DWORD PTR [edi]
  643617:	39 70 0c             	cmp    DWORD PTR [eax+0xc],esi
  64361a:	73 05                	jae    0x643621
  64361c:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  64361f:	eb 04                	jmp    0x643625
  643621:	8b d0                	mov    edx,eax
  643623:	8b 00                	mov    eax,DWORD PTR [eax]
  643625:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  643628:	84 db                	test   bl,bl
  64362a:	74 eb                	je     0x643617
  64362c:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  64362f:	3b d0                	cmp    edx,eax
  643631:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  643635:	74 1a                	je     0x643651
  643637:	8b 0f                	mov    ecx,DWORD PTR [edi]
  643639:	3b 4a 0c             	cmp    ecx,DWORD PTR [edx+0xc]
  64363c:	72 13                	jb     0x643651
  64363e:	8d 44 24 18          	lea    eax,[esp+0x18]
  643642:	8b 10                	mov    edx,DWORD PTR [eax]
  643644:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  643648:	5f                   	pop    edi
  643649:	5e                   	pop    esi
  64364a:	89 10                	mov    DWORD PTR [eax],edx
  64364c:	5b                   	pop    ebx
  64364d:	59                   	pop    ecx
  64364e:	c2 08 00             	ret    0x8
  643651:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  643655:	8d 44 24 0c          	lea    eax,[esp+0xc]
  643659:	8b 10                	mov    edx,DWORD PTR [eax]
  64365b:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  64365f:	5f                   	pop    edi
  643660:	5e                   	pop    esi
  643661:	89 10                	mov    DWORD PTR [eax],edx
  643663:	5b                   	pop    ebx
  643664:	59                   	pop    ecx
  643665:	c2 08 00             	ret    0x8
  643668:	cc                   	int3
  643669:	cc                   	int3
  64366a:	cc                   	int3
  64366b:	cc                   	int3
  64366c:	cc                   	int3
  64366d:	cc                   	int3
  64366e:	cc                   	int3
  64366f:	cc                   	int3
  643670:	c3                   	ret
  643671:	cc                   	int3
  643672:	cc                   	int3
  643673:	cc                   	int3
  643674:	cc                   	int3
  643675:	cc                   	int3
  643676:	cc                   	int3
  643677:	cc                   	int3
  643678:	cc                   	int3
  643679:	cc                   	int3
  64367a:	cc                   	int3
  64367b:	cc                   	int3
  64367c:	cc                   	int3
  64367d:	cc                   	int3
  64367e:	cc                   	int3
  64367f:	cc                   	int3
  643680:	8b c1                	mov    eax,ecx
  643682:	33 c9                	xor    ecx,ecx
  643684:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  643687:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  64368a:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  64368d:	c7 00 e8 7d 8a 00    	mov    DWORD PTR [eax],0x8a7de8
  643693:	c3                   	ret
  643694:	cc                   	int3
  643695:	cc                   	int3
  643696:	cc                   	int3
  643697:	cc                   	int3
  643698:	cc                   	int3
  643699:	cc                   	int3
  64369a:	cc                   	int3
  64369b:	cc                   	int3
  64369c:	cc                   	int3
  64369d:	cc                   	int3
  64369e:	cc                   	int3
  64369f:	cc                   	int3
  6436a0:	56                   	push   esi
  6436a1:	8b f1                	mov    esi,ecx
  6436a3:	e8 48 fe ff ff       	call   0x6434f0
  6436a8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  6436ad:	74 09                	je     0x6436b8
  6436af:	56                   	push   esi
  6436b0:	e8 4b f4 00 00       	call   0x652b00
  6436b5:	83 c4 04             	add    esp,0x4
  6436b8:	8b c6                	mov    eax,esi
  6436ba:	5e                   	pop    esi
  6436bb:	c2 04 00             	ret    0x4
  6436be:	cc                   	int3
  6436bf:	cc                   	int3
  6436c0:	8b c1                	mov    eax,ecx
  6436c2:	33 c9                	xor    ecx,ecx
  6436c4:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  6436c7:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  6436ca:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  6436cd:	c7 00 00 7e 8a 00    	mov    DWORD PTR [eax],0x8a7e00
  6436d3:	c3                   	ret
  6436d4:	cc                   	int3
  6436d5:	cc                   	int3
  6436d6:	cc                   	int3
  6436d7:	cc                   	int3
  6436d8:	cc                   	int3
  6436d9:	cc                   	int3
  6436da:	cc                   	int3
  6436db:	cc                   	int3
  6436dc:	cc                   	int3
  6436dd:	cc                   	int3
  6436de:	cc                   	int3
  6436df:	cc                   	int3
  6436e0:	56                   	push   esi
  6436e1:	8b f1                	mov    esi,ecx
  6436e3:	e8 a8 fe ff ff       	call   0x643590
  6436e8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  6436ed:	74 09                	je     0x6436f8
  6436ef:	56                   	push   esi
  6436f0:	e8 0b f4 00 00       	call   0x652b00
  6436f5:	83 c4 04             	add    esp,0x4
  6436f8:	8b c6                	mov    eax,esi
  6436fa:	5e                   	pop    esi
  6436fb:	c2 04 00             	ret    0x4
  6436fe:	cc                   	int3
  6436ff:	cc                   	int3
  643700:	c3                   	ret
  643701:	cc                   	int3
  643702:	cc                   	int3
  643703:	cc                   	int3
  643704:	cc                   	int3
  643705:	cc                   	int3
  643706:	cc                   	int3
  643707:	cc                   	int3
  643708:	cc                   	int3
  643709:	cc                   	int3
  64370a:	cc                   	int3
  64370b:	cc                   	int3
  64370c:	cc                   	int3
  64370d:	cc                   	int3
  64370e:	cc                   	int3
  64370f:	cc                   	int3
  643710:	c3                   	ret
  643711:	cc                   	int3
  643712:	cc                   	int3
  643713:	cc                   	int3
  643714:	cc                   	int3
  643715:	cc                   	int3
  643716:	cc                   	int3
  643717:	cc                   	int3
  643718:	cc                   	int3
  643719:	cc                   	int3
  64371a:	cc                   	int3
  64371b:	cc                   	int3
  64371c:	cc                   	int3
  64371d:	cc                   	int3
  64371e:	cc                   	int3
  64371f:	cc                   	int3
  643720:	8b c1                	mov    eax,ecx
  643722:	c2 04 00             	ret    0x4
  643725:	cc                   	int3
  643726:	cc                   	int3
  643727:	cc                   	int3
  643728:	cc                   	int3
  643729:	cc                   	int3
  64372a:	cc                   	int3
  64372b:	cc                   	int3
  64372c:	cc                   	int3
  64372d:	cc                   	int3
  64372e:	cc                   	int3
  64372f:	cc                   	int3
  643730:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  643733:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  643736:	53                   	push   ebx
  643737:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  64373a:	84 db                	test   bl,bl
  64373c:	56                   	push   esi
  64373d:	57                   	push   edi
  64373e:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  643742:	75 17                	jne    0x64375b
  643744:	8b 37                	mov    esi,DWORD PTR [edi]
  643746:	3b 70 0c             	cmp    esi,DWORD PTR [eax+0xc]
  643749:	73 06                	jae    0x643751
  64374b:	8b d0                	mov    edx,eax
  64374d:	8b 00                	mov    eax,DWORD PTR [eax]
  64374f:	eb 03                	jmp    0x643754
  643751:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  643754:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  643757:	84 db                	test   bl,bl
  643759:	74 eb                	je     0x643746
  64375b:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  64375e:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  643761:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  643764:	84 db                	test   bl,bl
  643766:	75 1d                	jne    0x643785
  643768:	8b 37                	mov    esi,DWORD PTR [edi]
  64376a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  643770:	39 70 0c             	cmp    DWORD PTR [eax+0xc],esi
  643773:	73 05                	jae    0x64377a
  643775:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  643778:	eb 04                	jmp    0x64377e
  64377a:	8b c8                	mov    ecx,eax
  64377c:	8b 00                	mov    eax,DWORD PTR [eax]
  64377e:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  643781:	84 db                	test   bl,bl
  643783:	74 eb                	je     0x643770
  643785:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  643789:	5f                   	pop    edi
  64378a:	5e                   	pop    esi
  64378b:	89 08                	mov    DWORD PTR [eax],ecx
  64378d:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  643790:	5b                   	pop    ebx
  643791:	c2 08 00             	ret    0x8
  643794:	cc                   	int3
  643795:	cc                   	int3
  643796:	cc                   	int3
  643797:	cc                   	int3
  643798:	cc                   	int3
  643799:	cc                   	int3
  64379a:	cc                   	int3
  64379b:	cc                   	int3
  64379c:	cc                   	int3
  64379d:	cc                   	int3
  64379e:	cc                   	int3
  64379f:	cc                   	int3
  6437a0:	8b c1                	mov    eax,ecx
  6437a2:	c2 04 00             	ret    0x4
  6437a5:	cc                   	int3
  6437a6:	cc                   	int3
  6437a7:	cc                   	int3
  6437a8:	cc                   	int3
  6437a9:	cc                   	int3
  6437aa:	cc                   	int3
  6437ab:	cc                   	int3
  6437ac:	cc                   	int3
  6437ad:	cc                   	int3
  6437ae:	cc                   	int3
  6437af:	cc                   	int3
  6437b0:	8b c1                	mov    eax,ecx
  6437b2:	c2 04 00             	ret    0x4
  6437b5:	cc                   	int3
  6437b6:	cc                   	int3
  6437b7:	cc                   	int3
  6437b8:	cc                   	int3
  6437b9:	cc                   	int3
  6437ba:	cc                   	int3
  6437bb:	cc                   	int3
  6437bc:	cc                   	int3
  6437bd:	cc                   	int3
  6437be:	cc                   	int3
  6437bf:	cc                   	int3
  6437c0:	56                   	push   esi
  6437c1:	8b f1                	mov    esi,ecx
  6437c3:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6437c6:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  6437c9:	51                   	push   ecx
  6437ca:	8b ce                	mov    ecx,esi
  6437cc:	e8 6f c6 ff ff       	call   0x63fe40
  6437d1:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6437d4:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  6437d7:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6437da:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  6437e1:	89 00                	mov    DWORD PTR [eax],eax
  6437e3:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  6437e6:	89 76 08             	mov    DWORD PTR [esi+0x8],esi
  6437e9:	5e                   	pop    esi
  6437ea:	c3                   	ret
  6437eb:	cc                   	int3
  6437ec:	cc                   	int3
  6437ed:	cc                   	int3
  6437ee:	cc                   	int3
  6437ef:	cc                   	int3
  6437f0:	56                   	push   esi
  6437f1:	8b f1                	mov    esi,ecx
  6437f3:	e8 98 c6 ff ff       	call   0x63fe90
  6437f8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  6437fb:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  6437ff:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643802:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  643805:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643808:	89 00                	mov    DWORD PTR [eax],eax
  64380a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  64380d:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  643810:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  643817:	5e                   	pop    esi
  643818:	c3                   	ret
  643819:	cc                   	int3
  64381a:	cc                   	int3
  64381b:	cc                   	int3
  64381c:	cc                   	int3
  64381d:	cc                   	int3
  64381e:	cc                   	int3
  64381f:	cc                   	int3
  643820:	8b c1                	mov    eax,ecx
  643822:	c2 08 00             	ret    0x8
  643825:	cc                   	int3
  643826:	cc                   	int3
  643827:	cc                   	int3
  643828:	cc                   	int3
  643829:	cc                   	int3
  64382a:	cc                   	int3
  64382b:	cc                   	int3
  64382c:	cc                   	int3
  64382d:	cc                   	int3
  64382e:	cc                   	int3
  64382f:	cc                   	int3
  643830:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  643834:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  643838:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  64383c:	6a 00                	push   0x0
  64383e:	50                   	push   eax
  64383f:	51                   	push   ecx
  643840:	52                   	push   edx
  643841:	e8 ea c6 ff ff       	call   0x63ff30
  643846:	83 c4 10             	add    esp,0x10
  643849:	c3                   	ret
  64384a:	cc                   	int3
  64384b:	cc                   	int3
  64384c:	cc                   	int3
  64384d:	cc                   	int3
  64384e:	cc                   	int3
  64384f:	cc                   	int3
  643850:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  643854:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  643858:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  64385c:	6a 00                	push   0x0
  64385e:	50                   	push   eax
  64385f:	51                   	push   ecx
  643860:	52                   	push   edx
  643861:	e8 1a c7 ff ff       	call   0x63ff80
  643866:	83 c4 10             	add    esp,0x10
  643869:	c3                   	ret
  64386a:	cc                   	int3
  64386b:	cc                   	int3
  64386c:	cc                   	int3
  64386d:	cc                   	int3
  64386e:	cc                   	int3
  64386f:	cc                   	int3
  643870:	e9 5b c7 ff ff       	jmp    0x63ffd0
  643875:	cc                   	int3
  643876:	cc                   	int3
  643877:	cc                   	int3
  643878:	cc                   	int3
  643879:	cc                   	int3
  64387a:	cc                   	int3
  64387b:	cc                   	int3
  64387c:	cc                   	int3
  64387d:	cc                   	int3
  64387e:	cc                   	int3
  64387f:	cc                   	int3
  643880:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  643884:	57                   	push   edi
  643885:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  643889:	3b c7                	cmp    eax,edi
  64388b:	89 44 24 08          	mov    DWORD PTR [esp+0x8],eax
  64388f:	74 21                	je     0x6438b2
  643891:	56                   	push   esi
  643892:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  643896:	eb 08                	jmp    0x6438a0
  643898:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  64389f:	90                   	nop
  6438a0:	ff 06                	inc    DWORD PTR [esi]
  6438a2:	8d 4c 24 0c          	lea    ecx,[esp+0xc]
  6438a6:	e8 e5 60 fe ff       	call   0x629990
  6438ab:	39 7c 24 0c          	cmp    DWORD PTR [esp+0xc],edi
  6438af:	75 ef                	jne    0x6438a0
  6438b1:	5e                   	pop    esi
  6438b2:	5f                   	pop    edi
  6438b3:	c3                   	ret
  6438b4:	cc                   	int3
  6438b5:	cc                   	int3
  6438b6:	cc                   	int3
  6438b7:	cc                   	int3
  6438b8:	cc                   	int3
  6438b9:	cc                   	int3
  6438ba:	cc                   	int3
  6438bb:	cc                   	int3
  6438bc:	cc                   	int3
  6438bd:	cc                   	int3
  6438be:	cc                   	int3
  6438bf:	cc                   	int3
  6438c0:	51                   	push   ecx
  6438c1:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  6438c5:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6438c9:	c6 04 24 00          	mov    BYTE PTR [esp],0x0
  6438cd:	8b 04 24             	mov    eax,DWORD PTR [esp]
  6438d0:	50                   	push   eax
  6438d1:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6438d5:	51                   	push   ecx
  6438d6:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  6438da:	52                   	push   edx
  6438db:	50                   	push   eax
  6438dc:	51                   	push   ecx
  6438dd:	e8 de 3f ff ff       	call   0x6378c0
  6438e2:	83 c4 18             	add    esp,0x18
  6438e5:	c3                   	ret
  6438e6:	cc                   	int3
  6438e7:	cc                   	int3
  6438e8:	cc                   	int3
  6438e9:	cc                   	int3
  6438ea:	cc                   	int3
  6438eb:	cc                   	int3
  6438ec:	cc                   	int3
  6438ed:	cc                   	int3
  6438ee:	cc                   	int3
  6438ef:	cc                   	int3
  6438f0:	51                   	push   ecx
  6438f1:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  6438f5:	c6 04 24 00          	mov    BYTE PTR [esp],0x0
  6438f9:	8b 04 24             	mov    eax,DWORD PTR [esp]
  6438fc:	50                   	push   eax
  6438fd:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  643901:	51                   	push   ecx
  643902:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  643906:	51                   	push   ecx
  643907:	52                   	push   edx
  643908:	50                   	push   eax
  643909:	e8 f2 6a fe ff       	call   0x62a400
  64390e:	83 c4 18             	add    esp,0x18
  643911:	c2 0c 00             	ret    0xc
  643914:	cc                   	int3
  643915:	cc                   	int3
  643916:	cc                   	int3
  643917:	cc                   	int3
  643918:	cc                   	int3
  643919:	cc                   	int3
  64391a:	cc                   	int3
  64391b:	cc                   	int3
  64391c:	cc                   	int3
  64391d:	cc                   	int3
  64391e:	cc                   	int3
  64391f:	cc                   	int3
  643920:	51                   	push   ecx
  643921:	8b 04 24             	mov    eax,DWORD PTR [esp]
  643924:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  643928:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  64392c:	50                   	push   eax
  64392d:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  643931:	51                   	push   ecx
  643932:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  643936:	52                   	push   edx
  643937:	50                   	push   eax
  643938:	51                   	push   ecx
  643939:	e8 82 c7 ff ff       	call   0x6400c0
  64393e:	83 c4 18             	add    esp,0x18
  643941:	c3                   	ret
  643942:	cc                   	int3
  643943:	cc                   	int3
  643944:	cc                   	int3
  643945:	cc                   	int3
  643946:	cc                   	int3
  643947:	cc                   	int3
  643948:	cc                   	int3
  643949:	cc                   	int3
  64394a:	cc                   	int3
  64394b:	cc                   	int3
  64394c:	cc                   	int3
  64394d:	cc                   	int3
  64394e:	cc                   	int3
  64394f:	cc                   	int3
  643950:	53                   	push   ebx
  643951:	55                   	push   ebp
  643952:	56                   	push   esi
  643953:	57                   	push   edi
  643954:	8b f1                	mov    esi,ecx
  643956:	8b 6e 08             	mov    ebp,DWORD PTR [esi+0x8]
  643959:	6a 00                	push   0x0
  64395b:	8d 7e 0c             	lea    edi,[esi+0xc]
  64395e:	8d 44 24 18          	lea    eax,[esp+0x18]
  643962:	50                   	push   eax
  643963:	8d 1c af             	lea    ebx,[edi+ebp*4]
  643966:	53                   	push   ebx
  643967:	57                   	push   edi
  643968:	e8 c3 c5 ff ff       	call   0x63ff30
  64396d:	83 c4 10             	add    esp,0x10
  643970:	3b c3                	cmp    eax,ebx
  643972:	73 1a                	jae    0x64398e
  643974:	8b 08                	mov    ecx,DWORD PTR [eax]
  643976:	3b 4c 24 14          	cmp    ecx,DWORD PTR [esp+0x14]
  64397a:	75 12                	jne    0x64398e
  64397c:	2b c7                	sub    eax,edi
  64397e:	c1 f8 02             	sar    eax,0x2
  643981:	03 c5                	add    eax,ebp
  643983:	8b 44 86 0c          	mov    eax,DWORD PTR [esi+eax*4+0xc]
  643987:	5f                   	pop    edi
  643988:	5e                   	pop    esi
  643989:	5d                   	pop    ebp
  64398a:	5b                   	pop    ebx
  64398b:	c2 04 00             	ret    0x4
  64398e:	5f                   	pop    edi
  64398f:	5e                   	pop    esi
  643990:	5d                   	pop    ebp
  643991:	33 c0                	xor    eax,eax
  643993:	5b                   	pop    ebx
  643994:	c2 04 00             	ret    0x4
  643997:	cc                   	int3
  643998:	cc                   	int3
  643999:	cc                   	int3
  64399a:	cc                   	int3
  64399b:	cc                   	int3
  64399c:	cc                   	int3
  64399d:	cc                   	int3
  64399e:	cc                   	int3
  64399f:	cc                   	int3
  6439a0:	53                   	push   ebx
  6439a1:	55                   	push   ebp
  6439a2:	56                   	push   esi
  6439a3:	57                   	push   edi
  6439a4:	8b f1                	mov    esi,ecx
  6439a6:	8b 2e                	mov    ebp,DWORD PTR [esi]
  6439a8:	6a 00                	push   0x0
  6439aa:	8d 7e 08             	lea    edi,[esi+0x8]
  6439ad:	8d 44 24 18          	lea    eax,[esp+0x18]
  6439b1:	50                   	push   eax
  6439b2:	8d 1c af             	lea    ebx,[edi+ebp*4]
  6439b5:	53                   	push   ebx
  6439b6:	57                   	push   edi
  6439b7:	e8 74 c5 ff ff       	call   0x63ff30
  6439bc:	83 c4 10             	add    esp,0x10
  6439bf:	3b c3                	cmp    eax,ebx
  6439c1:	73 1b                	jae    0x6439de
  6439c3:	8b 08                	mov    ecx,DWORD PTR [eax]
  6439c5:	3b 4c 24 14          	cmp    ecx,DWORD PTR [esp+0x14]
  6439c9:	75 13                	jne    0x6439de
  6439cb:	2b c7                	sub    eax,edi
  6439cd:	c1 f8 02             	sar    eax,0x2
  6439d0:	8d 54 45 02          	lea    edx,[ebp+eax*2+0x2]
  6439d4:	5f                   	pop    edi
  6439d5:	8d 04 96             	lea    eax,[esi+edx*4]
  6439d8:	5e                   	pop    esi
  6439d9:	5d                   	pop    ebp
  6439da:	5b                   	pop    ebx
  6439db:	c2 04 00             	ret    0x4
  6439de:	5f                   	pop    edi
  6439df:	5e                   	pop    esi
  6439e0:	5d                   	pop    ebp
  6439e1:	33 c0                	xor    eax,eax
  6439e3:	5b                   	pop    ebx
  6439e4:	c2 04 00             	ret    0x4
  6439e7:	cc                   	int3
  6439e8:	cc                   	int3
  6439e9:	cc                   	int3
  6439ea:	cc                   	int3
  6439eb:	cc                   	int3
  6439ec:	cc                   	int3
  6439ed:	cc                   	int3
  6439ee:	cc                   	int3
  6439ef:	cc                   	int3
  6439f0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  6439f3:	56                   	push   esi
  6439f4:	57                   	push   edi
  6439f5:	8d 71 10             	lea    esi,[ecx+0x10]
  6439f8:	6a 00                	push   0x0
  6439fa:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  6439fe:	51                   	push   ecx
  6439ff:	8d 3c 86             	lea    edi,[esi+eax*4]
  643a02:	57                   	push   edi
  643a03:	56                   	push   esi
  643a04:	e8 27 c5 ff ff       	call   0x63ff30
  643a09:	83 c4 10             	add    esp,0x10
  643a0c:	3b c7                	cmp    eax,edi
  643a0e:	73 12                	jae    0x643a22
  643a10:	8b 10                	mov    edx,DWORD PTR [eax]
  643a12:	3b 54 24 0c          	cmp    edx,DWORD PTR [esp+0xc]
  643a16:	75 0a                	jne    0x643a22
  643a18:	2b c6                	sub    eax,esi
  643a1a:	5f                   	pop    edi
  643a1b:	c1 f8 02             	sar    eax,0x2
  643a1e:	5e                   	pop    esi
  643a1f:	c2 04 00             	ret    0x4
  643a22:	5f                   	pop    edi
  643a23:	83 c8 ff             	or     eax,0xffffffff
  643a26:	5e                   	pop    esi
  643a27:	c2 04 00             	ret    0x4
  643a2a:	cc                   	int3
  643a2b:	cc                   	int3
  643a2c:	cc                   	int3
  643a2d:	cc                   	int3
  643a2e:	cc                   	int3
  643a2f:	cc                   	int3
  643a30:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  643a33:	56                   	push   esi
  643a34:	57                   	push   edi
  643a35:	8d 74 81 10          	lea    esi,[ecx+eax*4+0x10]
  643a39:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  643a3c:	6a 00                	push   0x0
  643a3e:	8d 54 24 10          	lea    edx,[esp+0x10]
  643a42:	52                   	push   edx
  643a43:	8d 3c 8e             	lea    edi,[esi+ecx*4]
  643a46:	57                   	push   edi
  643a47:	56                   	push   esi
  643a48:	e8 33 c5 ff ff       	call   0x63ff80
  643a4d:	83 c4 10             	add    esp,0x10
  643a50:	3b c7                	cmp    eax,edi
  643a52:	73 0a                	jae    0x643a5e
  643a54:	2b c6                	sub    eax,esi
  643a56:	5f                   	pop    edi
  643a57:	c1 f8 02             	sar    eax,0x2
  643a5a:	5e                   	pop    esi
  643a5b:	c2 04 00             	ret    0x4
  643a5e:	5f                   	pop    edi
  643a5f:	83 c8 ff             	or     eax,0xffffffff
  643a62:	5e                   	pop    esi
  643a63:	c2 04 00             	ret    0x4
  643a66:	cc                   	int3
  643a67:	cc                   	int3
  643a68:	cc                   	int3
  643a69:	cc                   	int3
  643a6a:	cc                   	int3
  643a6b:	cc                   	int3
  643a6c:	cc                   	int3
  643a6d:	cc                   	int3
  643a6e:	cc                   	int3
  643a6f:	cc                   	int3
  643a70:	56                   	push   esi
  643a71:	8b f1                	mov    esi,ecx
  643a73:	e8 a8 c6 ff ff       	call   0x640120
  643a78:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643a7d:	74 11                	je     0x643a90
  643a7f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643a85:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643a88:	03 c8                	add    ecx,eax
  643a8a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643a90:	8b c6                	mov    eax,esi
  643a92:	5e                   	pop    esi
  643a93:	c2 04 00             	ret    0x4
  643a96:	cc                   	int3
  643a97:	cc                   	int3
  643a98:	cc                   	int3
  643a99:	cc                   	int3
  643a9a:	cc                   	int3
  643a9b:	cc                   	int3
  643a9c:	cc                   	int3
  643a9d:	cc                   	int3
  643a9e:	cc                   	int3
  643a9f:	cc                   	int3
  643aa0:	56                   	push   esi
  643aa1:	8b f1                	mov    esi,ecx
  643aa3:	e8 a8 c7 ff ff       	call   0x640250
  643aa8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643aad:	74 11                	je     0x643ac0
  643aaf:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643ab5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643ab8:	03 c8                	add    ecx,eax
  643aba:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643ac0:	8b c6                	mov    eax,esi
  643ac2:	5e                   	pop    esi
  643ac3:	c2 04 00             	ret    0x4
  643ac6:	cc                   	int3
  643ac7:	cc                   	int3
  643ac8:	cc                   	int3
  643ac9:	cc                   	int3
  643aca:	cc                   	int3
  643acb:	cc                   	int3
  643acc:	cc                   	int3
  643acd:	cc                   	int3
  643ace:	cc                   	int3
  643acf:	cc                   	int3
  643ad0:	56                   	push   esi
  643ad1:	8b f1                	mov    esi,ecx
  643ad3:	e8 68 c8 ff ff       	call   0x640340
  643ad8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643add:	74 11                	je     0x643af0
  643adf:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643ae5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643ae8:	03 c8                	add    ecx,eax
  643aea:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643af0:	8b c6                	mov    eax,esi
  643af2:	5e                   	pop    esi
  643af3:	c2 04 00             	ret    0x4
  643af6:	cc                   	int3
  643af7:	cc                   	int3
  643af8:	cc                   	int3
  643af9:	cc                   	int3
  643afa:	cc                   	int3
  643afb:	cc                   	int3
  643afc:	cc                   	int3
  643afd:	cc                   	int3
  643afe:	cc                   	int3
  643aff:	cc                   	int3
  643b00:	56                   	push   esi
  643b01:	8b f1                	mov    esi,ecx
  643b03:	e8 08 c9 ff ff       	call   0x640410
  643b08:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643b0d:	74 11                	je     0x643b20
  643b0f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643b15:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643b18:	03 c8                	add    ecx,eax
  643b1a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643b20:	8b c6                	mov    eax,esi
  643b22:	5e                   	pop    esi
  643b23:	c2 04 00             	ret    0x4
  643b26:	cc                   	int3
  643b27:	cc                   	int3
  643b28:	cc                   	int3
  643b29:	cc                   	int3
  643b2a:	cc                   	int3
  643b2b:	cc                   	int3
  643b2c:	cc                   	int3
  643b2d:	cc                   	int3
  643b2e:	cc                   	int3
  643b2f:	cc                   	int3
  643b30:	56                   	push   esi
  643b31:	8b f1                	mov    esi,ecx
  643b33:	e8 88 c9 ff ff       	call   0x6404c0
  643b38:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643b3d:	74 11                	je     0x643b50
  643b3f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643b45:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643b48:	03 c8                	add    ecx,eax
  643b4a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643b50:	8b c6                	mov    eax,esi
  643b52:	5e                   	pop    esi
  643b53:	c2 04 00             	ret    0x4
  643b56:	cc                   	int3
  643b57:	cc                   	int3
  643b58:	cc                   	int3
  643b59:	cc                   	int3
  643b5a:	cc                   	int3
  643b5b:	cc                   	int3
  643b5c:	cc                   	int3
  643b5d:	cc                   	int3
  643b5e:	cc                   	int3
  643b5f:	cc                   	int3
  643b60:	6a ff                	push   0xffffffff
  643b62:	68 d8 9b 87 00       	push   0x879bd8
  643b67:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  643b6d:	50                   	push   eax
  643b6e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  643b75:	51                   	push   ecx
  643b76:	56                   	push   esi
  643b77:	8b f1                	mov    esi,ecx
  643b79:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  643b7d:	c7 06 18 7e 8a 00    	mov    DWORD PTR [esi],0x8a7e18
  643b83:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  643b86:	8b 0d b4 0e 92 00    	mov    ecx,DWORD PTR ds:0x920eb4
  643b8c:	50                   	push   eax
  643b8d:	a1 ac 0e 92 00       	mov    eax,ds:0x920eac
  643b92:	8d 14 c8             	lea    edx,[eax+ecx*8]
  643b95:	52                   	push   edx
  643b96:	50                   	push   eax
  643b97:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  643b9e:	00 
  643b9f:	e8 4c 16 f9 ff       	call   0x5d51f0
  643ba4:	83 c4 0c             	add    esp,0xc
  643ba7:	8d 48 08             	lea    ecx,[eax+0x8]
  643baa:	51                   	push   ecx
  643bab:	50                   	push   eax
  643bac:	b9 a8 0e 92 00       	mov    ecx,0x920ea8
  643bb1:	e8 7a 85 dd ff       	call   0x41c130
  643bb6:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  643bb9:	56                   	push   esi
  643bba:	c7 44 24 14 ff ff ff 	mov    DWORD PTR [esp+0x14],0xffffffff
  643bc1:	ff 
  643bc2:	c7 06 70 09 89 00    	mov    DWORD PTR [esi],0x890970
  643bc8:	e8 83 1e f9 ff       	call   0x5d5a50
  643bcd:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  643bd1:	5e                   	pop    esi
  643bd2:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  643bd9:	83 c4 10             	add    esp,0x10
  643bdc:	c3                   	ret
  643bdd:	cc                   	int3
  643bde:	cc                   	int3
  643bdf:	cc                   	int3
  643be0:	6a ff                	push   0xffffffff
  643be2:	68 f8 9b 87 00       	push   0x879bf8
  643be7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  643bed:	50                   	push   eax
  643bee:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  643bf5:	51                   	push   ecx
  643bf6:	56                   	push   esi
  643bf7:	8b f1                	mov    esi,ecx
  643bf9:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  643bfd:	56                   	push   esi
  643bfe:	68 c0 0f 62 00       	push   0x620fc0
  643c03:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  643c07:	c7 06 70 09 89 00    	mov    DWORD PTR [esi],0x890970
  643c0d:	89 4e 04             	mov    DWORD PTR [esi+0x4],ecx
  643c10:	e8 1b 3d f9 ff       	call   0x5d7930
  643c15:	8d 4e 08             	lea    ecx,[esi+0x8]
  643c18:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  643c1f:	00 
  643c20:	e8 cb bd ff ff       	call   0x63f9f0
  643c25:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  643c29:	c7 06 18 7e 8a 00    	mov    DWORD PTR [esi],0x8a7e18
  643c2f:	8b c6                	mov    eax,esi
  643c31:	5e                   	pop    esi
  643c32:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  643c39:	83 c4 10             	add    esp,0x10
  643c3c:	c2 04 00             	ret    0x4
  643c3f:	cc                   	int3
  643c40:	56                   	push   esi
  643c41:	8b f1                	mov    esi,ecx
  643c43:	e8 18 ff ff ff       	call   0x643b60
  643c48:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643c4d:	74 09                	je     0x643c58
  643c4f:	56                   	push   esi
  643c50:	e8 ab ee 00 00       	call   0x652b00
  643c55:	83 c4 04             	add    esp,0x4
  643c58:	8b c6                	mov    eax,esi
  643c5a:	5e                   	pop    esi
  643c5b:	c2 04 00             	ret    0x4
  643c5e:	cc                   	int3
  643c5f:	cc                   	int3
  643c60:	56                   	push   esi
  643c61:	8b f1                	mov    esi,ecx
  643c63:	e8 e8 c8 ff ff       	call   0x640550
  643c68:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643c6d:	74 11                	je     0x643c80
  643c6f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643c75:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643c78:	03 c8                	add    ecx,eax
  643c7a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643c80:	8b c6                	mov    eax,esi
  643c82:	5e                   	pop    esi
  643c83:	c2 04 00             	ret    0x4
  643c86:	cc                   	int3
  643c87:	cc                   	int3
  643c88:	cc                   	int3
  643c89:	cc                   	int3
  643c8a:	cc                   	int3
  643c8b:	cc                   	int3
  643c8c:	cc                   	int3
  643c8d:	cc                   	int3
  643c8e:	cc                   	int3
  643c8f:	cc                   	int3
  643c90:	56                   	push   esi
  643c91:	8b f1                	mov    esi,ecx
  643c93:	e8 38 cb ff ff       	call   0x6407d0
  643c98:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643c9d:	74 11                	je     0x643cb0
  643c9f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643ca5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643ca8:	03 c8                	add    ecx,eax
  643caa:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643cb0:	8b c6                	mov    eax,esi
  643cb2:	5e                   	pop    esi
  643cb3:	c2 04 00             	ret    0x4
  643cb6:	cc                   	int3
  643cb7:	cc                   	int3
  643cb8:	cc                   	int3
  643cb9:	cc                   	int3
  643cba:	cc                   	int3
  643cbb:	cc                   	int3
  643cbc:	cc                   	int3
  643cbd:	cc                   	int3
  643cbe:	cc                   	int3
  643cbf:	cc                   	int3
  643cc0:	56                   	push   esi
  643cc1:	8b f1                	mov    esi,ecx
  643cc3:	e8 a8 cb ff ff       	call   0x640870
  643cc8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643ccd:	74 11                	je     0x643ce0
  643ccf:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643cd5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643cd8:	03 c8                	add    ecx,eax
  643cda:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643ce0:	8b c6                	mov    eax,esi
  643ce2:	5e                   	pop    esi
  643ce3:	c2 04 00             	ret    0x4
  643ce6:	cc                   	int3
  643ce7:	cc                   	int3
  643ce8:	cc                   	int3
  643ce9:	cc                   	int3
  643cea:	cc                   	int3
  643ceb:	cc                   	int3
  643cec:	cc                   	int3
  643ced:	cc                   	int3
  643cee:	cc                   	int3
  643cef:	cc                   	int3
  643cf0:	56                   	push   esi
  643cf1:	8b f1                	mov    esi,ecx
  643cf3:	e8 a8 cc ff ff       	call   0x6409a0
  643cf8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643cfd:	74 11                	je     0x643d10
  643cff:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643d05:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643d08:	03 c8                	add    ecx,eax
  643d0a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643d10:	8b c6                	mov    eax,esi
  643d12:	5e                   	pop    esi
  643d13:	c2 04 00             	ret    0x4
  643d16:	cc                   	int3
  643d17:	cc                   	int3
  643d18:	cc                   	int3
  643d19:	cc                   	int3
  643d1a:	cc                   	int3
  643d1b:	cc                   	int3
  643d1c:	cc                   	int3
  643d1d:	cc                   	int3
  643d1e:	cc                   	int3
  643d1f:	cc                   	int3
  643d20:	56                   	push   esi
  643d21:	8b f1                	mov    esi,ecx
  643d23:	e8 48 ce ff ff       	call   0x640b70
  643d28:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643d2d:	74 11                	je     0x643d40
  643d2f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643d35:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643d38:	03 c8                	add    ecx,eax
  643d3a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643d40:	8b c6                	mov    eax,esi
  643d42:	5e                   	pop    esi
  643d43:	c2 04 00             	ret    0x4
  643d46:	cc                   	int3
  643d47:	cc                   	int3
  643d48:	cc                   	int3
  643d49:	cc                   	int3
  643d4a:	cc                   	int3
  643d4b:	cc                   	int3
  643d4c:	cc                   	int3
  643d4d:	cc                   	int3
  643d4e:	cc                   	int3
  643d4f:	cc                   	int3
  643d50:	6a ff                	push   0xffffffff
  643d52:	68 27 9c 87 00       	push   0x879c27
  643d57:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  643d5d:	50                   	push   eax
  643d5e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  643d65:	83 ec 08             	sub    esp,0x8
  643d68:	56                   	push   esi
  643d69:	8b f1                	mov    esi,ecx
  643d6b:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  643d6f:	c7 06 20 7b 8a 00    	mov    DWORD PTR [esi],0x8a7b20
  643d75:	a1 90 03 92 00       	mov    eax,ds:0x920390
  643d7a:	8b c8                	mov    ecx,eax
  643d7c:	83 c0 30             	add    eax,0x30
  643d7f:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  643d86:	00 
  643d87:	a3 90 03 92 00       	mov    ds:0x920390,eax
  643d8c:	89 4c 24 08          	mov    DWORD PTR [esp+0x8],ecx
  643d90:	85 c9                	test   ecx,ecx
  643d92:	c6 44 24 14 01       	mov    BYTE PTR [esp+0x14],0x1
  643d97:	74 1e                	je     0x643db7
  643d99:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  643d9c:	68 78 09 89 00       	push   0x890978
  643da1:	68 78 09 89 00       	push   0x890978
  643da6:	6a 00                	push   0x0
  643da8:	6a 00                	push   0x0
  643daa:	68 78 7d 8a 00       	push   0x8a7d78
  643daf:	50                   	push   eax
  643db0:	6a 00                	push   0x0
  643db2:	e8 49 d1 ff ff       	call   0x640f00
  643db7:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  643dbb:	c7 06 f8 66 8a 00    	mov    DWORD PTR [esi],0x8a66f8
  643dc1:	5e                   	pop    esi
  643dc2:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  643dc9:	83 c4 14             	add    esp,0x14
  643dcc:	c3                   	ret
  643dcd:	cc                   	int3
  643dce:	cc                   	int3
  643dcf:	cc                   	int3
  643dd0:	56                   	push   esi
  643dd1:	8b f1                	mov    esi,ecx
  643dd3:	e8 68 da ff ff       	call   0x641840
  643dd8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643ddd:	74 11                	je     0x643df0
  643ddf:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643de5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643de8:	03 c8                	add    ecx,eax
  643dea:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643df0:	8b c6                	mov    eax,esi
  643df2:	5e                   	pop    esi
  643df3:	c2 04 00             	ret    0x4
  643df6:	cc                   	int3
  643df7:	cc                   	int3
  643df8:	cc                   	int3
  643df9:	cc                   	int3
  643dfa:	cc                   	int3
  643dfb:	cc                   	int3
  643dfc:	cc                   	int3
  643dfd:	cc                   	int3
  643dfe:	cc                   	int3
  643dff:	cc                   	int3
  643e00:	56                   	push   esi
  643e01:	8b f1                	mov    esi,ecx
  643e03:	e8 28 dc ff ff       	call   0x641a30
  643e08:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643e0d:	74 11                	je     0x643e20
  643e0f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643e15:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643e18:	03 c8                	add    ecx,eax
  643e1a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643e20:	8b c6                	mov    eax,esi
  643e22:	5e                   	pop    esi
  643e23:	c2 04 00             	ret    0x4
  643e26:	cc                   	int3
  643e27:	cc                   	int3
  643e28:	cc                   	int3
  643e29:	cc                   	int3
  643e2a:	cc                   	int3
  643e2b:	cc                   	int3
  643e2c:	cc                   	int3
  643e2d:	cc                   	int3
  643e2e:	cc                   	int3
  643e2f:	cc                   	int3
  643e30:	56                   	push   esi
  643e31:	8b f1                	mov    esi,ecx
  643e33:	e8 e8 df ff ff       	call   0x641e20
  643e38:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643e3d:	74 11                	je     0x643e50
  643e3f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643e45:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643e48:	03 c8                	add    ecx,eax
  643e4a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643e50:	8b c6                	mov    eax,esi
  643e52:	5e                   	pop    esi
  643e53:	c2 04 00             	ret    0x4
  643e56:	cc                   	int3
  643e57:	cc                   	int3
  643e58:	cc                   	int3
  643e59:	cc                   	int3
  643e5a:	cc                   	int3
  643e5b:	cc                   	int3
  643e5c:	cc                   	int3
  643e5d:	cc                   	int3
  643e5e:	cc                   	int3
  643e5f:	cc                   	int3
  643e60:	6a ff                	push   0xffffffff
  643e62:	68 5f 9c 87 00       	push   0x879c5f
  643e67:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  643e6d:	50                   	push   eax
  643e6e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  643e75:	83 ec 08             	sub    esp,0x8
  643e78:	53                   	push   ebx
  643e79:	56                   	push   esi
  643e7a:	8b f1                	mov    esi,ecx
  643e7c:	89 74 24 08          	mov    DWORD PTR [esp+0x8],esi
  643e80:	c7 06 e0 73 8a 00    	mov    DWORD PTR [esi],0x8a73e0
  643e86:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  643e89:	33 db                	xor    ebx,ebx
  643e8b:	3b c3                	cmp    eax,ebx
  643e8d:	89 5c 24 18          	mov    DWORD PTR [esp+0x18],ebx
  643e91:	74 0f                	je     0x643ea2
  643e93:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  643e96:	8b 0d b0 03 92 00    	mov    ecx,DWORD PTR ds:0x9203b0
  643e9c:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  643e9f:	50                   	push   eax
  643ea0:	eb 6e                	jmp    0x643f10
  643ea2:	e8 79 4e 0a 00       	call   0x6e8d20
  643ea7:	83 f8 04             	cmp    eax,0x4
  643eaa:	74 7e                	je     0x643f2a
  643eac:	e8 2f 4f 0a 00       	call   0x6e8de0
  643eb1:	d8 5e 14             	fcomp  DWORD PTR [esi+0x14]
  643eb4:	df e0                	fnstsw ax
  643eb6:	f6 c4 01             	test   ah,0x1
  643eb9:	75 6f                	jne    0x643f2a
  643ebb:	8b 0d 90 03 92 00    	mov    ecx,DWORD PTR ds:0x920390
  643ec1:	8b c1                	mov    eax,ecx
  643ec3:	83 c1 20             	add    ecx,0x20
  643ec6:	89 0d 90 03 92 00    	mov    DWORD PTR ds:0x920390,ecx
  643ecc:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  643ed0:	3b c3                	cmp    eax,ebx
  643ed2:	74 2c                	je     0x643f00
  643ed4:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  643ed7:	c7 40 04 20 00 00 00 	mov    DWORD PTR [eax+0x4],0x20
  643ede:	3b cb                	cmp    ecx,ebx
  643ee0:	c6 44 24 18 02       	mov    BYTE PTR [esp+0x18],0x2
  643ee5:	c7 00 20 7c 8a 00    	mov    DWORD PTR [eax],0x8a7c20
  643eeb:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  643eee:	89 58 0c             	mov    DWORD PTR [eax+0xc],ebx
  643ef1:	89 58 10             	mov    DWORD PTR [eax+0x10],ebx
  643ef4:	74 0a                	je     0x643f00
  643ef6:	53                   	push   ebx
  643ef7:	51                   	push   ecx
  643ef8:	e8 43 00 ff ff       	call   0x633f40
  643efd:	83 c4 08             	add    esp,0x8
  643f00:	8b 56 10             	mov    edx,DWORD PTR [esi+0x10]
  643f03:	a1 b0 03 92 00       	mov    eax,ds:0x9203b0
  643f08:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  643f0b:	88 5c 24 18          	mov    BYTE PTR [esp+0x18],bl
  643f0f:	52                   	push   edx
  643f10:	e8 4b f0 ff ff       	call   0x642f60
  643f15:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  643f18:	3b c3                	cmp    eax,ebx
  643f1a:	74 0e                	je     0x643f2a
  643f1c:	53                   	push   ebx
  643f1d:	6a 18                	push   0x18
  643f1f:	b9 30 5b 92 00       	mov    ecx,0x925b30
  643f24:	50                   	push   eax
  643f25:	e8 46 c4 f8 ff       	call   0x5d0370
  643f2a:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  643f2e:	c7 06 f8 66 8a 00    	mov    DWORD PTR [esi],0x8a66f8
  643f34:	5e                   	pop    esi
  643f35:	5b                   	pop    ebx
  643f36:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  643f3d:	83 c4 14             	add    esp,0x14
  643f40:	c3                   	ret
  643f41:	cc                   	int3
  643f42:	cc                   	int3
  643f43:	cc                   	int3
  643f44:	cc                   	int3
  643f45:	cc                   	int3
  643f46:	cc                   	int3
  643f47:	cc                   	int3
  643f48:	cc                   	int3
  643f49:	cc                   	int3
  643f4a:	cc                   	int3
  643f4b:	cc                   	int3
  643f4c:	cc                   	int3
  643f4d:	cc                   	int3
  643f4e:	cc                   	int3
  643f4f:	cc                   	int3
  643f50:	56                   	push   esi
  643f51:	8b f1                	mov    esi,ecx
  643f53:	e8 68 df ff ff       	call   0x641ec0
  643f58:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643f5d:	74 11                	je     0x643f70
  643f5f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643f65:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643f68:	03 c8                	add    ecx,eax
  643f6a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643f70:	8b c6                	mov    eax,esi
  643f72:	5e                   	pop    esi
  643f73:	c2 04 00             	ret    0x4
  643f76:	cc                   	int3
  643f77:	cc                   	int3
  643f78:	cc                   	int3
  643f79:	cc                   	int3
  643f7a:	cc                   	int3
  643f7b:	cc                   	int3
  643f7c:	cc                   	int3
  643f7d:	cc                   	int3
  643f7e:	cc                   	int3
  643f7f:	cc                   	int3
  643f80:	56                   	push   esi
  643f81:	8b f1                	mov    esi,ecx
  643f83:	e8 58 e5 ff ff       	call   0x6424e0
  643f88:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  643f8d:	74 11                	je     0x643fa0
  643f8f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  643f95:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  643f98:	03 c8                	add    ecx,eax
  643f9a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  643fa0:	8b c6                	mov    eax,esi
  643fa2:	5e                   	pop    esi
  643fa3:	c2 04 00             	ret    0x4
  643fa6:	cc                   	int3
  643fa7:	cc                   	int3
  643fa8:	cc                   	int3
  643fa9:	cc                   	int3
  643faa:	cc                   	int3
  643fab:	cc                   	int3
  643fac:	cc                   	int3
  643fad:	cc                   	int3
  643fae:	cc                   	int3
  643faf:	cc                   	int3
  643fb0:	e9 3b f5 ff ff       	jmp    0x6434f0
  643fb5:	cc                   	int3
  643fb6:	cc                   	int3
  643fb7:	cc                   	int3
  643fb8:	cc                   	int3
  643fb9:	cc                   	int3
  643fba:	cc                   	int3
  643fbb:	cc                   	int3
  643fbc:	cc                   	int3
  643fbd:	cc                   	int3
  643fbe:	cc                   	int3
  643fbf:	cc                   	int3
  643fc0:	53                   	push   ebx
  643fc1:	56                   	push   esi
  643fc2:	8b f1                	mov    esi,ecx
  643fc4:	e8 87 16 ff ff       	call   0x635650
  643fc9:	8d 46 10             	lea    eax,[esi+0x10]
  643fcc:	b9 32 00 00 00       	mov    ecx,0x32
  643fd1:	33 db                	xor    ebx,ebx
  643fd3:	89 18                	mov    DWORD PTR [eax],ebx
  643fd5:	89 58 08             	mov    DWORD PTR [eax+0x8],ebx
  643fd8:	89 58 04             	mov    DWORD PTR [eax+0x4],ebx
  643fdb:	83 c0 0c             	add    eax,0xc
  643fde:	49                   	dec    ecx
  643fdf:	75 f2                	jne    0x643fd3
  643fe1:	8a 44 24 0c          	mov    al,BYTE PTR [esp+0xc]
  643fe5:	89 1e                	mov    DWORD PTR [esi],ebx
  643fe7:	c7 46 04 ff ff ff ff 	mov    DWORD PTR [esi+0x4],0xffffffff
  643fee:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  643ff1:	c7 46 0c 32 00 00 00 	mov    DWORD PTR [esi+0xc],0x32
  643ff8:	c7 86 68 02 00 00 ff 	mov    DWORD PTR [esi+0x268],0xffffffff
  643fff:	ff ff ff 
  644002:	c7 86 6c 02 00 00 01 	mov    DWORD PTR [esi+0x26c],0x1
  644009:	00 00 00 
  64400c:	89 9e 70 02 00 00    	mov    DWORD PTR [esi+0x270],ebx
  644012:	89 9e 74 02 00 00    	mov    DWORD PTR [esi+0x274],ebx
  644018:	88 86 81 02 00 00    	mov    BYTE PTR [esi+0x281],al
  64401e:	89 9e 84 02 00 00    	mov    DWORD PTR [esi+0x284],ebx
  644024:	89 9e 88 02 00 00    	mov    DWORD PTR [esi+0x288],ebx
  64402a:	e8 a1 fc fe ff       	call   0x633cd0
  64402f:	89 86 7c 02 00 00    	mov    DWORD PTR [esi+0x27c],eax
  644035:	88 9e 80 02 00 00    	mov    BYTE PTR [esi+0x280],bl
  64403b:	89 1e                	mov    DWORD PTR [esi],ebx
  64403d:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  644040:	c7 86 78 02 00 00 78 	mov    DWORD PTR [esi+0x278],0x8a7e78
  644047:	7e 8a 00 
  64404a:	c7 46 04 ff ff ff ff 	mov    DWORD PTR [esi+0x4],0xffffffff
  644051:	8b c6                	mov    eax,esi
  644053:	5e                   	pop    esi
  644054:	5b                   	pop    ebx
  644055:	c2 04 00             	ret    0x4
  644058:	cc                   	int3
  644059:	cc                   	int3
  64405a:	cc                   	int3
  64405b:	cc                   	int3
  64405c:	cc                   	int3
  64405d:	cc                   	int3
  64405e:	cc                   	int3
  64405f:	cc                   	int3
  644060:	8a 44 24 04          	mov    al,BYTE PTR [esp+0x4]
  644064:	56                   	push   esi
  644065:	8b f1                	mov    esi,ecx
  644067:	84 c0                	test   al,al
  644069:	8b 86 6c 02 00 00    	mov    eax,DWORD PTR [esi+0x26c]
  64406f:	74 1e                	je     0x64408f
  644071:	85 c0                	test   eax,eax
  644073:	75 2f                	jne    0x6440a4
  644075:	c7 86 6c 02 00 00 01 	mov    DWORD PTR [esi+0x26c],0x1
  64407c:	00 00 00 
  64407f:	e8 ec ec ff ff       	call   0x642d70
  644084:	8b ce                	mov    ecx,esi
  644086:	e8 85 fc fe ff       	call   0x633d10
  64408b:	5e                   	pop    esi
  64408c:	c2 04 00             	ret    0x4
  64408f:	85 c0                	test   eax,eax
  644091:	74 11                	je     0x6440a4
  644093:	8b ce                	mov    ecx,esi
  644095:	c7 86 6c 02 00 00 00 	mov    DWORD PTR [esi+0x26c],0x0
  64409c:	00 00 00 
  64409f:	e8 cc ec ff ff       	call   0x642d70
  6440a4:	8b ce                	mov    ecx,esi
  6440a6:	e8 65 fc fe ff       	call   0x633d10
  6440ab:	5e                   	pop    esi
  6440ac:	c2 04 00             	ret    0x4
  6440af:	cc                   	int3
  6440b0:	56                   	push   esi
  6440b1:	57                   	push   edi
  6440b2:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  6440b6:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  6440b9:	8b f1                	mov    esi,ecx
  6440bb:	3b 86 68 02 00 00    	cmp    eax,DWORD PTR [esi+0x268]
  6440c1:	74 07                	je     0x6440ca
  6440c3:	5f                   	pop    edi
  6440c4:	32 c0                	xor    al,al
  6440c6:	5e                   	pop    esi
  6440c7:	c2 04 00             	ret    0x4
  6440ca:	81 3f 88 00 00 00    	cmp    DWORD PTR [edi],0x88
  6440d0:	74 0c                	je     0x6440de
  6440d2:	8b 0d 14 5b 92 00    	mov    ecx,DWORD PTR ds:0x925b14
  6440d8:	89 0d f8 03 92 00    	mov    DWORD PTR ds:0x9203f8,ecx
  6440de:	8b 96 7c 02 00 00    	mov    edx,DWORD PTR [esi+0x27c]
  6440e4:	6a 02                	push   0x2
  6440e6:	6a 08                	push   0x8
  6440e8:	52                   	push   edx
  6440e9:	e8 12 c1 01 00       	call   0x660200
  6440ee:	8b 07                	mov    eax,DWORD PTR [edi]
  6440f0:	6a 02                	push   0x2
  6440f2:	6a 08                	push   0x8
  6440f4:	50                   	push   eax
  6440f5:	e8 06 c1 01 00       	call   0x660200
  6440fa:	8b 4f 08             	mov    ecx,DWORD PTR [edi+0x8]
  6440fd:	6a 02                	push   0x2
  6440ff:	8b d1                	mov    edx,ecx
  644101:	6a 20                	push   0x20
  644103:	52                   	push   edx
  644104:	89 4c 24 30          	mov    DWORD PTR [esp+0x30],ecx
  644108:	e8 f3 c0 01 00       	call   0x660200
  64410d:	8b 07                	mov    eax,DWORD PTR [edi]
  64410f:	83 c4 24             	add    esp,0x24
  644112:	3d 88 00 00 00       	cmp    eax,0x88
  644117:	75 17                	jne    0x644130
  644119:	8b ce                	mov    ecx,esi
  64411b:	e8 50 ec ff ff       	call   0x642d70
  644120:	8b ce                	mov    ecx,esi
  644122:	c6 86 80 02 00 00 00 	mov    BYTE PTR [esi+0x280],0x0
  644129:	e8 e2 fb fe ff       	call   0x633d10
  64412e:	eb 2c                	jmp    0x64415c
  644130:	3d 87 00 00 00       	cmp    eax,0x87
  644135:	75 17                	jne    0x64414e
  644137:	8b ce                	mov    ecx,esi
  644139:	e8 32 ec ff ff       	call   0x642d70
  64413e:	8b ce                	mov    ecx,esi
  644140:	c6 86 80 02 00 00 01 	mov    BYTE PTR [esi+0x280],0x1
  644147:	e8 c4 fb fe ff       	call   0x633d10
  64414c:	eb 0e                	jmp    0x64415c
  64414e:	3d 89 00 00 00       	cmp    eax,0x89
  644153:	75 07                	jne    0x64415c
  644155:	8b ce                	mov    ecx,esi
  644157:	e8 14 ec ff ff       	call   0x642d70
  64415c:	a1 14 5b 92 00       	mov    eax,ds:0x925b14
  644161:	57                   	push   edi
  644162:	8b ce                	mov    ecx,esi
  644164:	89 86 84 02 00 00    	mov    DWORD PTR [esi+0x284],eax
  64416a:	e8 a1 4d fe ff       	call   0x628f10
  64416f:	5f                   	pop    edi
  644170:	b0 01                	mov    al,0x1
  644172:	5e                   	pop    esi
  644173:	c2 04 00             	ret    0x4
  644176:	cc                   	int3
  644177:	cc                   	int3
  644178:	cc                   	int3
  644179:	cc                   	int3
  64417a:	cc                   	int3
  64417b:	cc                   	int3
  64417c:	cc                   	int3
  64417d:	cc                   	int3
  64417e:	cc                   	int3
  64417f:	cc                   	int3
  644180:	83 ec 10             	sub    esp,0x10
  644183:	c6 05 8a 03 92 00 01 	mov    BYTE PTR ds:0x92038a,0x1
  64418a:	e8 21 88 00 00       	call   0x64c9b0
  64418f:	85 c0                	test   eax,eax
  644191:	0f 84 8b 00 00 00    	je     0x644222
  644197:	6a 02                	push   0x2
  644199:	6a 08                	push   0x8
  64419b:	e8 c0 bf 01 00       	call   0x660160
  6441a0:	83 c4 08             	add    esp,0x8
  6441a3:	83 f8 ff             	cmp    eax,0xffffffff
  6441a6:	74 7a                	je     0x644222
  6441a8:	56                   	push   esi
  6441a9:	57                   	push   edi
  6441aa:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  6441b0:	8b 0d 4c 0e 92 00    	mov    ecx,DWORD PTR ds:0x920e4c
  6441b6:	8b 15 54 0e 92 00    	mov    edx,DWORD PTR ds:0x920e54
  6441bc:	8d 14 91             	lea    edx,[ecx+edx*4]
  6441bf:	3b ca                	cmp    ecx,edx
  6441c1:	74 11                	je     0x6441d4
  6441c3:	8b 31                	mov    esi,DWORD PTR [ecx]
  6441c5:	39 86 7c 02 00 00    	cmp    DWORD PTR [esi+0x27c],eax
  6441cb:	74 09                	je     0x6441d6
  6441cd:	83 c1 04             	add    ecx,0x4
  6441d0:	3b ca                	cmp    ecx,edx
  6441d2:	75 ef                	jne    0x6441c3
  6441d4:	33 f6                	xor    esi,esi
  6441d6:	6a 02                	push   0x2
  6441d8:	6a 08                	push   0x8
  6441da:	e8 21 bf 01 00       	call   0x660100
  6441df:	6a 02                	push   0x2
  6441e1:	6a 20                	push   0x20
  6441e3:	8b f8                	mov    edi,eax
  6441e5:	e8 16 bf 01 00       	call   0x660100
  6441ea:	8b 8e 68 02 00 00    	mov    ecx,DWORD PTR [esi+0x268]
  6441f0:	83 c4 10             	add    esp,0x10
  6441f3:	8d 54 24 0c          	lea    edx,[esp+0xc]
  6441f7:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  6441fb:	52                   	push   edx
  6441fc:	8b ce                	mov    ecx,esi
  6441fe:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  644202:	89 7c 24 10          	mov    DWORD PTR [esp+0x10],edi
  644206:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  64420a:	e8 a1 fe ff ff       	call   0x6440b0
  64420f:	6a 02                	push   0x2
  644211:	6a 08                	push   0x8
  644213:	e8 48 bf 01 00       	call   0x660160
  644218:	83 c4 08             	add    esp,0x8
  64421b:	83 f8 ff             	cmp    eax,0xffffffff
  64421e:	75 90                	jne    0x6441b0
  644220:	5f                   	pop    edi
  644221:	5e                   	pop    esi
  644222:	83 c4 10             	add    esp,0x10
  644225:	c3                   	ret
  644226:	cc                   	int3
  644227:	cc                   	int3
  644228:	cc                   	int3
  644229:	cc                   	int3
  64422a:	cc                   	int3
  64422b:	cc                   	int3
  64422c:	cc                   	int3
  64422d:	cc                   	int3
  64422e:	cc                   	int3
  64422f:	cc                   	int3
  644230:	e9 5b f3 ff ff       	jmp    0x643590
  644235:	cc                   	int3
  644236:	cc                   	int3
  644237:	cc                   	int3
  644238:	cc                   	int3
  644239:	cc                   	int3
  64423a:	cc                   	int3
  64423b:	cc                   	int3
  64423c:	cc                   	int3
  64423d:	cc                   	int3
  64423e:	cc                   	int3
  64423f:	cc                   	int3
  644240:	51                   	push   ecx
  644241:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  644245:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  644249:	51                   	push   ecx
  64424a:	8d 54 24 04          	lea    edx,[esp+0x4]
  64424e:	52                   	push   edx
  64424f:	b9 18 04 92 00       	mov    ecx,0x920418
  644254:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  644258:	e8 a3 f3 ff ff       	call   0x643600
  64425d:	8b 04 24             	mov    eax,DWORD PTR [esp]
  644260:	3b 05 1c 04 92 00    	cmp    eax,DWORD PTR ds:0x92041c
  644266:	74 05                	je     0x64426d
  644268:	8b 40 10             	mov    eax,DWORD PTR [eax+0x10]
  64426b:	59                   	pop    ecx
  64426c:	c3                   	ret
  64426d:	33 c0                	xor    eax,eax
  64426f:	59                   	pop    ecx
  644270:	c3                   	ret
  644271:	cc                   	int3
  644272:	cc                   	int3
  644273:	cc                   	int3
  644274:	cc                   	int3
  644275:	cc                   	int3
  644276:	cc                   	int3
  644277:	cc                   	int3
  644278:	cc                   	int3
  644279:	cc                   	int3
  64427a:	cc                   	int3
  64427b:	cc                   	int3
  64427c:	cc                   	int3
  64427d:	cc                   	int3
  64427e:	cc                   	int3
  64427f:	cc                   	int3
  644280:	56                   	push   esi
  644281:	8b f1                	mov    esi,ecx
  644283:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644286:	85 c0                	test   eax,eax
  644288:	74 4c                	je     0x6442d6
  64428a:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  64428d:	85 c0                	test   eax,eax
  64428f:	74 0e                	je     0x64429f
  644291:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  644295:	6a 00                	push   0x0
  644297:	6a 01                	push   0x1
  644299:	50                   	push   eax
  64429a:	e8 f1 fd fe ff       	call   0x634090
  64429f:	53                   	push   ebx
  6442a0:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  6442a4:	57                   	push   edi
  6442a5:	8b 7e 04             	mov    edi,DWORD PTR [esi+0x4]
  6442a8:	53                   	push   ebx
  6442a9:	8b cf                	mov    ecx,edi
  6442ab:	e8 a0 f6 ff ff       	call   0x643950
  6442b0:	85 c0                	test   eax,eax
  6442b2:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  6442b5:	75 1a                	jne    0x6442d1
  6442b7:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  6442ba:	51                   	push   ecx
  6442bb:	8b cf                	mov    ecx,edi
  6442bd:	e8 8e f6 ff ff       	call   0x643950
  6442c2:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  6442c5:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  6442c8:	5f                   	pop    edi
  6442c9:	5b                   	pop    ebx
  6442ca:	89 56 20             	mov    DWORD PTR [esi+0x20],edx
  6442cd:	5e                   	pop    esi
  6442ce:	c2 08 00             	ret    0x8
  6442d1:	5f                   	pop    edi
  6442d2:	89 5e 20             	mov    DWORD PTR [esi+0x20],ebx
  6442d5:	5b                   	pop    ebx
  6442d6:	5e                   	pop    esi
  6442d7:	c2 08 00             	ret    0x8
  6442da:	cc                   	int3
  6442db:	cc                   	int3
  6442dc:	cc                   	int3
  6442dd:	cc                   	int3
  6442de:	cc                   	int3
  6442df:	cc                   	int3
  6442e0:	51                   	push   ecx
  6442e1:	53                   	push   ebx
  6442e2:	8b 59 0c             	mov    ebx,DWORD PTR [ecx+0xc]
  6442e5:	85 db                	test   ebx,ebx
  6442e7:	89 4c 24 04          	mov    DWORD PTR [esp+0x4],ecx
  6442eb:	74 57                	je     0x644344
  6442ed:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  6442f0:	55                   	push   ebp
  6442f1:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  6442f5:	56                   	push   esi
  6442f6:	57                   	push   edi
  6442f7:	6a 00                	push   0x0
  6442f9:	8d 73 10             	lea    esi,[ebx+0x10]
  6442fc:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  644300:	51                   	push   ecx
  644301:	8d 3c 86             	lea    edi,[esi+eax*4]
  644304:	57                   	push   edi
  644305:	56                   	push   esi
  644306:	89 6c 24 28          	mov    DWORD PTR [esp+0x28],ebp
  64430a:	e8 21 bc ff ff       	call   0x63ff30
  64430f:	83 c4 10             	add    esp,0x10
  644312:	3b c7                	cmp    eax,edi
  644314:	73 0b                	jae    0x644321
  644316:	39 28                	cmp    DWORD PTR [eax],ebp
  644318:	75 07                	jne    0x644321
  64431a:	2b c6                	sub    eax,esi
  64431c:	c1 f8 02             	sar    eax,0x2
  64431f:	eb 03                	jmp    0x644324
  644321:	83 c8 ff             	or     eax,0xffffffff
  644324:	3b 43 04             	cmp    eax,DWORD PTR [ebx+0x4]
  644327:	5f                   	pop    edi
  644328:	5e                   	pop    esi
  644329:	5d                   	pop    ebp
  64432a:	73 18                	jae    0x644344
  64432c:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  644330:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  644334:	52                   	push   edx
  644335:	50                   	push   eax
  644336:	6a 01                	push   0x1
  644338:	e8 f3 fd fe ff       	call   0x634130
  64433d:	b0 01                	mov    al,0x1
  64433f:	5b                   	pop    ebx
  644340:	59                   	pop    ecx
  644341:	c2 08 00             	ret    0x8
  644344:	32 c0                	xor    al,al
  644346:	5b                   	pop    ebx
  644347:	59                   	pop    ecx
  644348:	c2 08 00             	ret    0x8
  64434b:	cc                   	int3
  64434c:	cc                   	int3
  64434d:	cc                   	int3
  64434e:	cc                   	int3
  64434f:	cc                   	int3
  644350:	51                   	push   ecx
  644351:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  644355:	53                   	push   ebx
  644356:	55                   	push   ebp
  644357:	56                   	push   esi
  644358:	8b f1                	mov    esi,ecx
  64435a:	8b 5e 0c             	mov    ebx,DWORD PTR [esi+0xc]
  64435d:	8b 4b 04             	mov    ecx,DWORD PTR [ebx+0x4]
  644360:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  644363:	57                   	push   edi
  644364:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  644368:	8d 7c 8b 10          	lea    edi,[ebx+ecx*4+0x10]
  64436c:	6a 00                	push   0x0
  64436e:	8d 44 24 14          	lea    eax,[esp+0x14]
  644372:	50                   	push   eax
  644373:	8d 2c 97             	lea    ebp,[edi+edx*4]
  644376:	55                   	push   ebp
  644377:	57                   	push   edi
  644378:	e8 03 bc ff ff       	call   0x63ff80
  64437d:	83 c4 10             	add    esp,0x10
  644380:	3b c5                	cmp    eax,ebp
  644382:	73 09                	jae    0x64438d
  644384:	2b c7                	sub    eax,edi
  644386:	c1 f8 02             	sar    eax,0x2
  644389:	8b e8                	mov    ebp,eax
  64438b:	eb 03                	jmp    0x644390
  64438d:	83 cd ff             	or     ebp,0xffffffff
  644390:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  644393:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  644396:	3b 68 08             	cmp    ebp,DWORD PTR [eax+0x8]
  644399:	8d 4c 88 10          	lea    ecx,[eax+ecx*4+0x10]
  64439d:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  6443a1:	0f 83 c5 00 00 00    	jae    0x64446c
  6443a7:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  6443ab:	d9 04 a9             	fld    DWORD PTR [ecx+ebp*4]
  6443ae:	da e9                	fucompp
  6443b0:	df e0                	fnstsw ax
  6443b2:	f6 c4 44             	test   ah,0x44
  6443b5:	7a 01                	jp     0x6443b8
  6443b7:	45                   	inc    ebp
  6443b8:	3b 6b 08             	cmp    ebp,DWORD PTR [ebx+0x8]
  6443bb:	0f 83 ab 00 00 00    	jae    0x64446c
  6443c1:	eb 04                	jmp    0x6443c7
  6443c3:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  6443c7:	d9 04 a9             	fld    DWORD PTR [ecx+ebp*4]
  6443ca:	d8 5c 24 1c          	fcomp  DWORD PTR [esp+0x1c]
  6443ce:	df e0                	fnstsw ax
  6443d0:	f6 c4 41             	test   ah,0x41
  6443d3:	0f 8a 93 00 00 00    	jp     0x64446c
  6443d9:	33 c0                	xor    eax,eax
  6443db:	b9 19 00 00 00       	mov    ecx,0x19
  6443e0:	bf 70 f1 91 00       	mov    edi,0x91f170
  6443e5:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  6443e7:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6443ea:	85 c0                	test   eax,eax
  6443ec:	74 14                	je     0x644402
  6443ee:	8b 0e                	mov    ecx,DWORD PTR [esi]
  6443f0:	8b 51 24             	mov    edx,DWORD PTR [ecx+0x24]
  6443f3:	8b c6                	mov    eax,esi
  6443f5:	2b c2                	sub    eax,edx
  6443f7:	8b 11                	mov    edx,DWORD PTR [ecx]
  6443f9:	c1 f8 06             	sar    eax,0x6
  6443fc:	50                   	push   eax
  6443fd:	ff 52 20             	call   DWORD PTR [edx+0x20]
  644400:	eb 02                	jmp    0x644404
  644402:	33 c0                	xor    eax,eax
  644404:	a3 cc f1 91 00       	mov    ds:0x91f1cc,eax
  644409:	8b 46 20             	mov    eax,DWORD PTR [esi+0x20]
  64440c:	a3 d0 f1 91 00       	mov    ds:0x91f1d0,eax
  644411:	8b 0e                	mov    ecx,DWORD PTR [esi]
  644413:	8b 51 08             	mov    edx,DWORD PTR [ecx+0x8]
  644416:	89 15 c8 f1 91 00    	mov    DWORD PTR ds:0x91f1c8,edx
  64441c:	8b 06                	mov    eax,DWORD PTR [esi]
  64441e:	8b 48 20             	mov    ecx,DWORD PTR [eax+0x20]
  644421:	85 c9                	test   ecx,ecx
  644423:	74 0f                	je     0x644434
  644425:	8b 11                	mov    edx,DWORD PTR [ecx]
  644427:	68 70 f1 91 00       	push   0x91f170
  64442c:	56                   	push   esi
  64442d:	ff 52 04             	call   DWORD PTR [edx+0x4]
  644430:	84 c0                	test   al,al
  644432:	74 29                	je     0x64445d
  644434:	8b 06                	mov    eax,DWORD PTR [esi]
  644436:	8a 48 2c             	mov    cl,BYTE PTR [eax+0x2c]
  644439:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  64443c:	33 d2                	xor    edx,edx
  64443e:	84 c9                	test   cl,cl
  644440:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  644443:	0f 95 c2             	setne  dl
  644446:	52                   	push   edx
  644447:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  64444a:	03 d1                	add    edx,ecx
  64444c:	03 d1                	add    edx,ecx
  64444e:	03 d5                	add    edx,ebp
  644450:	8b 44 90 10          	mov    eax,DWORD PTR [eax+edx*4+0x10]
  644454:	50                   	push   eax
  644455:	e8 e6 fa fe ff       	call   0x633f40
  64445a:	83 c4 08             	add    esp,0x8
  64445d:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  644460:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  644463:	45                   	inc    ebp
  644464:	3b e8                	cmp    ebp,eax
  644466:	0f 82 57 ff ff ff    	jb     0x6443c3
  64446c:	5f                   	pop    edi
  64446d:	5e                   	pop    esi
  64446e:	5d                   	pop    ebp
  64446f:	5b                   	pop    ebx
  644470:	59                   	pop    ecx
  644471:	c2 08 00             	ret    0x8
  644474:	cc                   	int3
  644475:	cc                   	int3
  644476:	cc                   	int3
  644477:	cc                   	int3
  644478:	cc                   	int3
  644479:	cc                   	int3
  64447a:	cc                   	int3
  64447b:	cc                   	int3
  64447c:	cc                   	int3
  64447d:	cc                   	int3
  64447e:	cc                   	int3
  64447f:	cc                   	int3
  644480:	53                   	push   ebx
  644481:	55                   	push   ebp
  644482:	8b d9                	mov    ebx,ecx
  644484:	8b 43 0c             	mov    eax,DWORD PTR [ebx+0xc]
  644487:	33 d2                	xor    edx,edx
  644489:	3b c2                	cmp    eax,edx
  64448b:	56                   	push   esi
  64448c:	57                   	push   edi
  64448d:	74 54                	je     0x6444e3
  64448f:	8b 0d a4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203a4
  644495:	33 c0                	xor    eax,eax
  644497:	3b ca                	cmp    ecx,edx
  644499:	76 13                	jbe    0x6444ae
  64449b:	eb 03                	jmp    0x6444a0
  64449d:	8d 49 00             	lea    ecx,[ecx+0x0]
  6444a0:	39 1c 85 48 e1 91 00 	cmp    DWORD PTR [eax*4+0x91e148],ebx
  6444a7:	74 08                	je     0x6444b1
  6444a9:	40                   	inc    eax
  6444aa:	3b c1                	cmp    eax,ecx
  6444ac:	72 f2                	jb     0x6444a0
  6444ae:	83 c8 ff             	or     eax,0xffffffff
  6444b1:	3b c1                	cmp    eax,ecx
  6444b3:	73 2e                	jae    0x6444e3
  6444b5:	8d 69 ff             	lea    ebp,[ecx-0x1]
  6444b8:	3b c5                	cmp    eax,ebp
  6444ba:	73 1a                	jae    0x6444d6
  6444bc:	8b cd                	mov    ecx,ebp
  6444be:	2b c8                	sub    ecx,eax
  6444c0:	8d 3c 85 48 e1 91 00 	lea    edi,[eax*4+0x91e148]
  6444c7:	8d 34 85 4c e1 91 00 	lea    esi,[eax*4+0x91e14c]
  6444ce:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  6444d0:	8b 0d a4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203a4
  6444d6:	89 14 8d 44 e1 91 00 	mov    DWORD PTR [ecx*4+0x91e144],edx
  6444dd:	89 2d a4 03 92 00    	mov    DWORD PTR ds:0x9203a4,ebp
  6444e3:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  6444e7:	8b 73 04             	mov    esi,DWORD PTR [ebx+0x4]
  6444ea:	b8 00 00 80 bf       	mov    eax,0xbf800000
  6444ef:	89 4b 10             	mov    DWORD PTR [ebx+0x10],ecx
  6444f2:	89 53 0c             	mov    DWORD PTR [ebx+0xc],edx
  6444f5:	89 43 1c             	mov    DWORD PTR [ebx+0x1c],eax
  6444f8:	89 53 14             	mov    DWORD PTR [ebx+0x14],edx
  6444fb:	89 43 18             	mov    DWORD PTR [ebx+0x18],eax
  6444fe:	89 53 24             	mov    DWORD PTR [ebx+0x24],edx
  644501:	89 53 28             	mov    DWORD PTR [ebx+0x28],edx
  644504:	89 53 2c             	mov    DWORD PTR [ebx+0x2c],edx
  644507:	8b 06                	mov    eax,DWORD PTR [esi]
  644509:	52                   	push   edx
  64450a:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  64450e:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  644511:	8d 7e 0c             	lea    edi,[esi+0xc]
  644514:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  644518:	51                   	push   ecx
  644519:	8d 2c 87             	lea    ebp,[edi+eax*4]
  64451c:	55                   	push   ebp
  64451d:	57                   	push   edi
  64451e:	e8 0d ba ff ff       	call   0x63ff30
  644523:	83 c4 10             	add    esp,0x10
  644526:	3b c5                	cmp    eax,ebp
  644528:	73 1a                	jae    0x644544
  64452a:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  64452e:	39 10                	cmp    DWORD PTR [eax],edx
  644530:	75 12                	jne    0x644544
  644532:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  644535:	2b c7                	sub    eax,edi
  644537:	c1 f8 02             	sar    eax,0x2
  64453a:	03 c1                	add    eax,ecx
  64453c:	8b 44 86 0c          	mov    eax,DWORD PTR [esi+eax*4+0xc]
  644540:	33 ff                	xor    edi,edi
  644542:	eb 04                	jmp    0x644548
  644544:	33 ff                	xor    edi,edi
  644546:	33 c0                	xor    eax,eax
  644548:	3b c7                	cmp    eax,edi
  64454a:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  64454d:	75 27                	jne    0x644576
  64454f:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644552:	50                   	push   eax
  644553:	8b ce                	mov    ecx,esi
  644555:	e8 f6 f3 ff ff       	call   0x643950
  64455a:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  64455d:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  644560:	89 4b 20             	mov    DWORD PTR [ebx+0x20],ecx
  644563:	89 7b 30             	mov    DWORD PTR [ebx+0x30],edi
  644566:	89 7b 34             	mov    DWORD PTR [ebx+0x34],edi
  644569:	89 7b 38             	mov    DWORD PTR [ebx+0x38],edi
  64456c:	89 7b 3c             	mov    DWORD PTR [ebx+0x3c],edi
  64456f:	5f                   	pop    edi
  644570:	5e                   	pop    esi
  644571:	5d                   	pop    ebp
  644572:	5b                   	pop    ebx
  644573:	c2 08 00             	ret    0x8
  644576:	8b 16                	mov    edx,DWORD PTR [esi]
  644578:	89 53 20             	mov    DWORD PTR [ebx+0x20],edx
  64457b:	89 7b 30             	mov    DWORD PTR [ebx+0x30],edi
  64457e:	89 7b 34             	mov    DWORD PTR [ebx+0x34],edi
  644581:	89 7b 38             	mov    DWORD PTR [ebx+0x38],edi
  644584:	89 7b 3c             	mov    DWORD PTR [ebx+0x3c],edi
  644587:	5f                   	pop    edi
  644588:	5e                   	pop    esi
  644589:	5d                   	pop    ebp
  64458a:	5b                   	pop    ebx
  64458b:	c2 08 00             	ret    0x8
  64458e:	cc                   	int3
  64458f:	cc                   	int3
  644590:	56                   	push   esi
  644591:	8b f1                	mov    esi,ecx
  644593:	e8 c8 0a ff ff       	call   0x635060
  644598:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  64459b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  6445a2:	8b c6                	mov    eax,esi
  6445a4:	5e                   	pop    esi
  6445a5:	c3                   	ret
  6445a6:	cc                   	int3
  6445a7:	cc                   	int3
  6445a8:	cc                   	int3
  6445a9:	cc                   	int3
  6445aa:	cc                   	int3
  6445ab:	cc                   	int3
  6445ac:	cc                   	int3
  6445ad:	cc                   	int3
  6445ae:	cc                   	int3
  6445af:	cc                   	int3
  6445b0:	56                   	push   esi
  6445b1:	8b f1                	mov    esi,ecx
  6445b3:	e8 58 0c ff ff       	call   0x635210
  6445b8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6445bb:	85 c0                	test   eax,eax
  6445bd:	74 0f                	je     0x6445ce
  6445bf:	6a 00                	push   0x0
  6445c1:	6a 24                	push   0x24
  6445c3:	50                   	push   eax
  6445c4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6445c9:	e8 a2 bd f8 ff       	call   0x5d0370
  6445ce:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  6445d5:	5e                   	pop    esi
  6445d6:	c3                   	ret
  6445d7:	cc                   	int3
  6445d8:	cc                   	int3
  6445d9:	cc                   	int3
  6445da:	cc                   	int3
  6445db:	cc                   	int3
  6445dc:	cc                   	int3
  6445dd:	cc                   	int3
  6445de:	cc                   	int3
  6445df:	cc                   	int3
  6445e0:	6a ff                	push   0xffffffff
  6445e2:	68 78 9c 87 00       	push   0x879c78
  6445e7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6445ed:	50                   	push   eax
  6445ee:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6445f5:	51                   	push   ecx
  6445f6:	33 c0                	xor    eax,eax
  6445f8:	56                   	push   esi
  6445f9:	8b f1                	mov    esi,ecx
  6445fb:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  6445ff:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  644602:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  644605:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  644608:	6a 14                	push   0x14
  64460a:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  64460e:	c7 06 80 7e 8a 00    	mov    DWORD PTR [esi],0x8a7e80
  644614:	e8 67 0a ff ff       	call   0x635080
  644619:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  64461d:	8b c6                	mov    eax,esi
  64461f:	5e                   	pop    esi
  644620:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  644627:	83 c4 10             	add    esp,0x10
  64462a:	c3                   	ret
  64462b:	cc                   	int3
  64462c:	cc                   	int3
  64462d:	cc                   	int3
  64462e:	cc                   	int3
  64462f:	cc                   	int3
  644630:	6a ff                	push   0xffffffff
  644632:	68 98 9c 87 00       	push   0x879c98
  644637:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  64463d:	50                   	push   eax
  64463e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  644645:	51                   	push   ecx
  644646:	33 c0                	xor    eax,eax
  644648:	56                   	push   esi
  644649:	8b f1                	mov    esi,ecx
  64464b:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  64464f:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  644652:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  644655:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  644658:	68 f8 08 00 00       	push   0x8f8
  64465d:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  644661:	c7 06 98 7e 8a 00    	mov    DWORD PTR [esi],0x8a7e98
  644667:	e8 14 7a dd ff       	call   0x41c080
  64466c:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  644670:	8b c6                	mov    eax,esi
  644672:	5e                   	pop    esi
  644673:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  64467a:	83 c4 10             	add    esp,0x10
  64467d:	c3                   	ret
  64467e:	cc                   	int3
  64467f:	cc                   	int3
  644680:	56                   	push   esi
  644681:	8b f1                	mov    esi,ecx
  644683:	e8 c8 0a ff ff       	call   0x635150
  644688:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  64468b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  644692:	8b c6                	mov    eax,esi
  644694:	5e                   	pop    esi
  644695:	c3                   	ret
  644696:	cc                   	int3
  644697:	cc                   	int3
  644698:	cc                   	int3
  644699:	cc                   	int3
  64469a:	cc                   	int3
  64469b:	cc                   	int3
  64469c:	cc                   	int3
  64469d:	cc                   	int3
  64469e:	cc                   	int3
  64469f:	cc                   	int3
  6446a0:	56                   	push   esi
  6446a1:	8b f1                	mov    esi,ecx
  6446a3:	e8 a8 4e fe ff       	call   0x629550
  6446a8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6446ab:	85 c0                	test   eax,eax
  6446ad:	74 0f                	je     0x6446be
  6446af:	6a 00                	push   0x0
  6446b1:	6a 1c                	push   0x1c
  6446b3:	50                   	push   eax
  6446b4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6446b9:	e8 b2 bc f8 ff       	call   0x5d0370
  6446be:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  6446c5:	5e                   	pop    esi
  6446c6:	c3                   	ret
  6446c7:	cc                   	int3
  6446c8:	cc                   	int3
  6446c9:	cc                   	int3
  6446ca:	cc                   	int3
  6446cb:	cc                   	int3
  6446cc:	cc                   	int3
  6446cd:	cc                   	int3
  6446ce:	cc                   	int3
  6446cf:	cc                   	int3
  6446d0:	56                   	push   esi
  6446d1:	8b f1                	mov    esi,ecx
  6446d3:	e8 c8 0a ff ff       	call   0x6351a0
  6446d8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  6446db:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  6446e2:	8b c6                	mov    eax,esi
  6446e4:	5e                   	pop    esi
  6446e5:	c3                   	ret
  6446e6:	cc                   	int3
  6446e7:	cc                   	int3
  6446e8:	cc                   	int3
  6446e9:	cc                   	int3
  6446ea:	cc                   	int3
  6446eb:	cc                   	int3
  6446ec:	cc                   	int3
  6446ed:	cc                   	int3
  6446ee:	cc                   	int3
  6446ef:	cc                   	int3
  6446f0:	56                   	push   esi
  6446f1:	8b f1                	mov    esi,ecx
  6446f3:	e8 08 0d ff ff       	call   0x635400
  6446f8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6446fb:	85 c0                	test   eax,eax
  6446fd:	74 0f                	je     0x64470e
  6446ff:	6a 00                	push   0x0
  644701:	6a 0c                	push   0xc
  644703:	50                   	push   eax
  644704:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644709:	e8 62 bc f8 ff       	call   0x5d0370
  64470e:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644715:	5e                   	pop    esi
  644716:	c3                   	ret
  644717:	cc                   	int3
  644718:	cc                   	int3
  644719:	cc                   	int3
  64471a:	cc                   	int3
  64471b:	cc                   	int3
  64471c:	cc                   	int3
  64471d:	cc                   	int3
  64471e:	cc                   	int3
  64471f:	cc                   	int3
  644720:	56                   	push   esi
  644721:	8b f1                	mov    esi,ecx
  644723:	e8 88 f8 ff ff       	call   0x643fb0
  644728:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64472d:	74 09                	je     0x644738
  64472f:	56                   	push   esi
  644730:	e8 cb e3 00 00       	call   0x652b00
  644735:	83 c4 04             	add    esp,0x4
  644738:	8b c6                	mov    eax,esi
  64473a:	5e                   	pop    esi
  64473b:	c2 04 00             	ret    0x4
  64473e:	cc                   	int3
  64473f:	cc                   	int3
  644740:	56                   	push   esi
  644741:	8b f1                	mov    esi,ecx
  644743:	e8 e8 fa ff ff       	call   0x644230
  644748:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64474d:	74 09                	je     0x644758
  64474f:	56                   	push   esi
  644750:	e8 ab e3 00 00       	call   0x652b00
  644755:	83 c4 04             	add    esp,0x4
  644758:	8b c6                	mov    eax,esi
  64475a:	5e                   	pop    esi
  64475b:	c2 04 00             	ret    0x4
  64475e:	cc                   	int3
  64475f:	cc                   	int3
  644760:	56                   	push   esi
  644761:	8b f1                	mov    esi,ecx
  644763:	e8 28 b7 ff ff       	call   0x63fe90
  644768:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  64476b:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  64476f:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644772:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  644775:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644778:	89 00                	mov    DWORD PTR [eax],eax
  64477a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  64477d:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  644780:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  644787:	8b c6                	mov    eax,esi
  644789:	5e                   	pop    esi
  64478a:	c2 08 00             	ret    0x8
  64478d:	cc                   	int3
  64478e:	cc                   	int3
  64478f:	cc                   	int3
  644790:	51                   	push   ecx
  644791:	56                   	push   esi
  644792:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  644796:	57                   	push   edi
  644797:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  64479b:	c6 44 24 08 00       	mov    BYTE PTR [esp+0x8],0x0
  6447a0:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  6447a4:	50                   	push   eax
  6447a5:	51                   	push   ecx
  6447a6:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  6447aa:	51                   	push   ecx
  6447ab:	56                   	push   esi
  6447ac:	57                   	push   edi
  6447ad:	e8 0e 31 ff ff       	call   0x6378c0
  6447b2:	83 c4 14             	add    esp,0x14
  6447b5:	8d 04 b7             	lea    eax,[edi+esi*4]
  6447b8:	5f                   	pop    edi
  6447b9:	5e                   	pop    esi
  6447ba:	59                   	pop    ecx
  6447bb:	c2 0c 00             	ret    0xc
  6447be:	cc                   	int3
  6447bf:	cc                   	int3
  6447c0:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  6447c4:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  6447c8:	50                   	push   eax
  6447c9:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  6447cd:	51                   	push   ecx
  6447ce:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  6447d2:	51                   	push   ecx
  6447d3:	52                   	push   edx
  6447d4:	50                   	push   eax
  6447d5:	e8 e6 b8 ff ff       	call   0x6400c0
  6447da:	83 c4 14             	add    esp,0x14
  6447dd:	c2 0c 00             	ret    0xc
  6447e0:	56                   	push   esi
  6447e1:	8b f1                	mov    esi,ecx
  6447e3:	e8 68 f5 ff ff       	call   0x643d50
  6447e8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  6447ed:	74 11                	je     0x644800
  6447ef:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  6447f5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6447f8:	03 c8                	add    ecx,eax
  6447fa:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  644800:	8b c6                	mov    eax,esi
  644802:	5e                   	pop    esi
  644803:	c2 04 00             	ret    0x4
  644806:	cc                   	int3
  644807:	cc                   	int3
  644808:	cc                   	int3
  644809:	cc                   	int3
  64480a:	cc                   	int3
  64480b:	cc                   	int3
  64480c:	cc                   	int3
  64480d:	cc                   	int3
  64480e:	cc                   	int3
  64480f:	cc                   	int3
  644810:	56                   	push   esi
  644811:	8b f1                	mov    esi,ecx
  644813:	e8 48 f6 ff ff       	call   0x643e60
  644818:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64481d:	74 11                	je     0x644830
  64481f:	8b 0d 94 03 92 00    	mov    ecx,DWORD PTR ds:0x920394
  644825:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644828:	03 c8                	add    ecx,eax
  64482a:	89 0d 94 03 92 00    	mov    DWORD PTR ds:0x920394,ecx
  644830:	8b c6                	mov    eax,esi
  644832:	5e                   	pop    esi
  644833:	c2 04 00             	ret    0x4
  644836:	cc                   	int3
  644837:	cc                   	int3
  644838:	cc                   	int3
  644839:	cc                   	int3
  64483a:	cc                   	int3
  64483b:	cc                   	int3
  64483c:	cc                   	int3
  64483d:	cc                   	int3
  64483e:	cc                   	int3
  64483f:	cc                   	int3
  644840:	e9 ab ec ff ff       	jmp    0x6434f0
  644845:	cc                   	int3
  644846:	cc                   	int3
  644847:	cc                   	int3
  644848:	cc                   	int3
  644849:	cc                   	int3
  64484a:	cc                   	int3
  64484b:	cc                   	int3
  64484c:	cc                   	int3
  64484d:	cc                   	int3
  64484e:	cc                   	int3
  64484f:	cc                   	int3
  644850:	8b 81 68 02 00 00    	mov    eax,DWORD PTR [ecx+0x268]
  644856:	83 ec 0c             	sub    esp,0xc
  644859:	85 c0                	test   eax,eax
  64485b:	7c 44                	jl     0x6448a1
  64485d:	8a 54 24 10          	mov    dl,BYTE PTR [esp+0x10]
  644861:	38 91 80 02 00 00    	cmp    BYTE PTR [ecx+0x280],dl
  644867:	74 38                	je     0x6448a1
  644869:	84 d2                	test   dl,dl
  64486b:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  64486f:	c7 44 24 08 00 00 00 	mov    DWORD PTR [esp+0x8],0x0
  644876:	00 
  644877:	74 17                	je     0x644890
  644879:	8d 04 24             	lea    eax,[esp]
  64487c:	50                   	push   eax
  64487d:	c7 44 24 04 87 00 00 	mov    DWORD PTR [esp+0x4],0x87
  644884:	00 
  644885:	e8 26 f8 ff ff       	call   0x6440b0
  64488a:	83 c4 0c             	add    esp,0xc
  64488d:	c2 04 00             	ret    0x4
  644890:	8d 14 24             	lea    edx,[esp]
  644893:	52                   	push   edx
  644894:	c7 44 24 04 88 00 00 	mov    DWORD PTR [esp+0x4],0x88
  64489b:	00 
  64489c:	e8 0f f8 ff ff       	call   0x6440b0
  6448a1:	83 c4 0c             	add    esp,0xc
  6448a4:	c2 04 00             	ret    0x4
  6448a7:	cc                   	int3
  6448a8:	cc                   	int3
  6448a9:	cc                   	int3
  6448aa:	cc                   	int3
  6448ab:	cc                   	int3
  6448ac:	cc                   	int3
  6448ad:	cc                   	int3
  6448ae:	cc                   	int3
  6448af:	cc                   	int3
  6448b0:	8b 81 68 02 00 00    	mov    eax,DWORD PTR [ecx+0x268]
  6448b6:	83 ec 0c             	sub    esp,0xc
  6448b9:	85 c0                	test   eax,eax
  6448bb:	7c 1d                	jl     0x6448da
  6448bd:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  6448c1:	8d 04 24             	lea    eax,[esp]
  6448c4:	50                   	push   eax
  6448c5:	c7 44 24 04 89 00 00 	mov    DWORD PTR [esp+0x4],0x89
  6448cc:	00 
  6448cd:	c7 44 24 0c 00 00 00 	mov    DWORD PTR [esp+0xc],0x0
  6448d4:	00 
  6448d5:	e8 d6 f7 ff ff       	call   0x6440b0
  6448da:	83 c4 0c             	add    esp,0xc
  6448dd:	c3                   	ret
  6448de:	cc                   	int3
  6448df:	cc                   	int3
  6448e0:	83 ec 14             	sub    esp,0x14
  6448e3:	55                   	push   ebp
  6448e4:	57                   	push   edi
  6448e5:	8b f9                	mov    edi,ecx
  6448e7:	8b 87 70 02 00 00    	mov    eax,DWORD PTR [edi+0x270]
  6448ed:	33 ed                	xor    ebp,ebp
  6448ef:	3b c5                	cmp    eax,ebp
  6448f1:	89 7c 24 08          	mov    DWORD PTR [esp+0x8],edi
  6448f5:	0f 84 74 01 00 00    	je     0x644a6f
  6448fb:	39 af 6c 02 00 00    	cmp    DWORD PTR [edi+0x26c],ebp
  644901:	0f 84 68 01 00 00    	je     0x644a6f
  644907:	56                   	push   esi
  644908:	8b b7 68 02 00 00    	mov    esi,DWORD PTR [edi+0x268]
  64490e:	3b f5                	cmp    esi,ebp
  644910:	0f 8c 58 01 00 00    	jl     0x644a6e
  644916:	53                   	push   ebx
  644917:	e8 54 fa fe ff       	call   0x634370
  64491c:	8b 5c b0 08          	mov    ebx,DWORD PTR [eax+esi*4+0x8]
  644920:	3b dd                	cmp    ebx,ebp
  644922:	0f 84 45 01 00 00    	je     0x644a6d
  644928:	53                   	push   ebx
  644929:	8b cf                	mov    ecx,edi
  64492b:	89 6c 24 1c          	mov    DWORD PTR [esp+0x1c],ebp
  64492f:	89 6c 24 24          	mov    DWORD PTR [esp+0x24],ebp
  644933:	89 6c 24 20          	mov    DWORD PTR [esp+0x20],ebp
  644937:	e8 54 e3 ff ff       	call   0x642c90
  64493c:	8b bf 70 02 00 00    	mov    edi,DWORD PTR [edi+0x270]
  644942:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  644945:	8b 2a                	mov    ebp,DWORD PTR [edx]
  644947:	8b f5                	mov    esi,ebp
  644949:	3b f2                	cmp    esi,edx
  64494b:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  64494f:	0f 84 18 01 00 00    	je     0x644a6d
  644955:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  644958:	3b 45 14             	cmp    eax,DWORD PTR [ebp+0x14]
  64495b:	74 02                	je     0x64495f
  64495d:	8b ee                	mov    ebp,esi
  64495f:	d9 46 20             	fld    DWORD PTR [esi+0x20]
  644962:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644968:	df e0                	fnstsw ax
  64496a:	f6 c4 05             	test   ah,0x5
  64496d:	0f 8b ed 00 00 00    	jnp    0x644a60
  644973:	d9 46 20             	fld    DWORD PTR [esi+0x20]
  644976:	d8 66 1c             	fsub   DWORD PTR [esi+0x1c]
  644979:	d8 15 68 09 89 00    	fcom   DWORD PTR ds:0x890968
  64497f:	df e0                	fnstsw ax
  644981:	f6 c4 05             	test   ah,0x5
  644984:	7a 02                	jp     0x644988
  644986:	d9 e0                	fchs
  644988:	d8 1d bc 53 8a 00    	fcomp  DWORD PTR ds:0x8a53bc
  64498e:	df e0                	fnstsw ax
  644990:	f6 c4 41             	test   ah,0x41
  644993:	0f 85 c7 00 00 00    	jne    0x644a60
  644999:	8b 7e 08             	mov    edi,DWORD PTR [esi+0x8]
  64499c:	85 ff                	test   edi,edi
  64499e:	75 30                	jne    0x6449d0
  6449a0:	3b ea                	cmp    ebp,edx
  6449a2:	8b cd                	mov    ecx,ebp
  6449a4:	74 2a                	je     0x6449d0
  6449a6:	3b ce                	cmp    ecx,esi
  6449a8:	74 20                	je     0x6449ca
  6449aa:	8b 41 14             	mov    eax,DWORD PTR [ecx+0x14]
  6449ad:	3b 46 14             	cmp    eax,DWORD PTR [esi+0x14]
  6449b0:	75 1e                	jne    0x6449d0
  6449b2:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  6449b5:	85 c0                	test   eax,eax
  6449b7:	75 11                	jne    0x6449ca
  6449b9:	d9 41 20             	fld    DWORD PTR [ecx+0x20]
  6449bc:	d8 5e 20             	fcomp  DWORD PTR [esi+0x20]
  6449bf:	df e0                	fnstsw ax
  6449c1:	f6 c4 41             	test   ah,0x41
  6449c4:	0f 84 8c 00 00 00    	je     0x644a56
  6449ca:	8b 09                	mov    ecx,DWORD PTR [ecx]
  6449cc:	3b ca                	cmp    ecx,edx
  6449ce:	75 d6                	jne    0x6449a6
  6449d0:	83 ff 04             	cmp    edi,0x4
  6449d3:	c7 44 24 18 00 00 00 	mov    DWORD PTR [esp+0x18],0x0
  6449da:	00 
  6449db:	77 79                	ja     0x644a56
  6449dd:	ff 24 bd 78 4a 64 00 	jmp    DWORD PTR [edi*4+0x644a78]
  6449e4:	d9 46 20             	fld    DWORD PTR [esi+0x20]
  6449e7:	d8 1d d4 33 89 00    	fcomp  DWORD PTR ds:0x8933d4
  6449ed:	df e0                	fnstsw ax
  6449ef:	f6 c4 01             	test   ah,0x1
  6449f2:	75 62                	jne    0x644a56
  6449f4:	d9 46 1c             	fld    DWORD PTR [esi+0x1c]
  6449f7:	d8 1d d4 33 89 00    	fcomp  DWORD PTR ds:0x8933d4
  6449fd:	df e0                	fnstsw ax
  6449ff:	f6 c4 05             	test   ah,0x5
  644a02:	7a 52                	jp     0x644a56
  644a04:	d9 46 1c             	fld    DWORD PTR [esi+0x1c]
  644a07:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644a0d:	eb 19                	jmp    0x644a28
  644a0f:	d9 46 20             	fld    DWORD PTR [esi+0x20]
  644a12:	d8 1d d4 33 89 00    	fcomp  DWORD PTR ds:0x8933d4
  644a18:	df e0                	fnstsw ax
  644a1a:	f6 c4 05             	test   ah,0x5
  644a1d:	7a 37                	jp     0x644a56
  644a1f:	d9 46 1c             	fld    DWORD PTR [esi+0x1c]
  644a22:	d8 1d d4 33 89 00    	fcomp  DWORD PTR ds:0x8933d4
  644a28:	df e0                	fnstsw ax
  644a2a:	f6 c4 01             	test   ah,0x1
  644a2d:	75 27                	jne    0x644a56
  644a2f:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  644a32:	85 c0                	test   eax,eax
  644a34:	8b 4e 20             	mov    ecx,DWORD PTR [esi+0x20]
  644a37:	8b 53 24             	mov    edx,DWORD PTR [ebx+0x24]
  644a3a:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  644a3e:	89 4c 24 20          	mov    DWORD PTR [esp+0x20],ecx
  644a42:	89 54 24 1c          	mov    DWORD PTR [esp+0x1c],edx
  644a46:	74 0e                	je     0x644a56
  644a48:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  644a4c:	8d 44 24 18          	lea    eax,[esp+0x18]
  644a50:	50                   	push   eax
  644a51:	e8 5a f6 ff ff       	call   0x6440b0
  644a56:	8b 4e 20             	mov    ecx,DWORD PTR [esi+0x20]
  644a59:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  644a5d:	89 4e 1c             	mov    DWORD PTR [esi+0x1c],ecx
  644a60:	8b 36                	mov    esi,DWORD PTR [esi]
  644a62:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  644a65:	3b f2                	cmp    esi,edx
  644a67:	0f 85 e8 fe ff ff    	jne    0x644955
  644a6d:	5b                   	pop    ebx
  644a6e:	5e                   	pop    esi
  644a6f:	5f                   	pop    edi
  644a70:	5d                   	pop    ebp
  644a71:	83 c4 14             	add    esp,0x14
  644a74:	c3                   	ret
  644a75:	8d 49 00             	lea    ecx,[ecx+0x0]
  644a78:	2f                   	das
  644a79:	4a                   	dec    edx
  644a7a:	64 00 e4             	fs add ah,ah
  644a7d:	49                   	dec    ecx
  644a7e:	64 00 0f             	add    BYTE PTR fs:[edi],cl
  644a81:	4a                   	dec    edx
  644a82:	64 00 e4             	fs add ah,ah
  644a85:	49                   	dec    ecx
  644a86:	64 00 0f             	add    BYTE PTR fs:[edi],cl
  644a89:	4a                   	dec    edx
  644a8a:	64 00 cc             	fs add ah,cl
  644a8d:	cc                   	int3
  644a8e:	cc                   	int3
  644a8f:	cc                   	int3
  644a90:	56                   	push   esi
  644a91:	8b f1                	mov    esi,ecx
  644a93:	e8 c8 05 ff ff       	call   0x635060
  644a98:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  644a9b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  644aa2:	8b c6                	mov    eax,esi
  644aa4:	5e                   	pop    esi
  644aa5:	c3                   	ret
  644aa6:	cc                   	int3
  644aa7:	cc                   	int3
  644aa8:	cc                   	int3
  644aa9:	cc                   	int3
  644aaa:	cc                   	int3
  644aab:	cc                   	int3
  644aac:	cc                   	int3
  644aad:	cc                   	int3
  644aae:	cc                   	int3
  644aaf:	cc                   	int3
  644ab0:	56                   	push   esi
  644ab1:	8b f1                	mov    esi,ecx
  644ab3:	e8 58 07 ff ff       	call   0x635210
  644ab8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644abb:	85 c0                	test   eax,eax
  644abd:	74 0f                	je     0x644ace
  644abf:	6a 00                	push   0x0
  644ac1:	6a 24                	push   0x24
  644ac3:	50                   	push   eax
  644ac4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644ac9:	e8 a2 b8 f8 ff       	call   0x5d0370
  644ace:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644ad5:	5e                   	pop    esi
  644ad6:	c3                   	ret
  644ad7:	cc                   	int3
  644ad8:	cc                   	int3
  644ad9:	cc                   	int3
  644ada:	cc                   	int3
  644adb:	cc                   	int3
  644adc:	cc                   	int3
  644add:	cc                   	int3
  644ade:	cc                   	int3
  644adf:	cc                   	int3
  644ae0:	56                   	push   esi
  644ae1:	8b f1                	mov    esi,ecx
  644ae3:	e8 28 07 ff ff       	call   0x635210
  644ae8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644aeb:	85 c0                	test   eax,eax
  644aed:	74 0f                	je     0x644afe
  644aef:	6a 00                	push   0x0
  644af1:	6a 24                	push   0x24
  644af3:	50                   	push   eax
  644af4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644af9:	e8 72 b8 f8 ff       	call   0x5d0370
  644afe:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644b05:	5e                   	pop    esi
  644b06:	c3                   	ret
  644b07:	cc                   	int3
  644b08:	cc                   	int3
  644b09:	cc                   	int3
  644b0a:	cc                   	int3
  644b0b:	cc                   	int3
  644b0c:	cc                   	int3
  644b0d:	cc                   	int3
  644b0e:	cc                   	int3
  644b0f:	cc                   	int3
  644b10:	e9 7b ea ff ff       	jmp    0x643590
  644b15:	cc                   	int3
  644b16:	cc                   	int3
  644b17:	cc                   	int3
  644b18:	cc                   	int3
  644b19:	cc                   	int3
  644b1a:	cc                   	int3
  644b1b:	cc                   	int3
  644b1c:	cc                   	int3
  644b1d:	cc                   	int3
  644b1e:	cc                   	int3
  644b1f:	cc                   	int3
  644b20:	d9 41 1c             	fld    DWORD PTR [ecx+0x1c]
  644b23:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644b29:	df e0                	fnstsw ax
  644b2b:	f6 c4 01             	test   ah,0x1
  644b2e:	74 15                	je     0x644b45
  644b30:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  644b34:	89 41 1c             	mov    DWORD PTR [ecx+0x1c],eax
  644b37:	a1 24 04 92 00       	mov    eax,ds:0x920424
  644b3c:	89 44 24 04          	mov    DWORD PTR [esp+0x4],eax
  644b40:	e9 9b f7 ff ff       	jmp    0x6442e0
  644b45:	c2 08 00             	ret    0x8
  644b48:	cc                   	int3
  644b49:	cc                   	int3
  644b4a:	cc                   	int3
  644b4b:	cc                   	int3
  644b4c:	cc                   	int3
  644b4d:	cc                   	int3
  644b4e:	cc                   	int3
  644b4f:	cc                   	int3
  644b50:	d9 41 1c             	fld    DWORD PTR [ecx+0x1c]
  644b53:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644b59:	df e0                	fnstsw ax
  644b5b:	f6 c4 01             	test   ah,0x1
  644b5e:	75 23                	jne    0x644b83
  644b60:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  644b64:	8b 15 30 04 92 00    	mov    edx,DWORD PTR ds:0x920430
  644b6a:	d8 61 1c             	fsub   DWORD PTR [ecx+0x1c]
  644b6d:	c7 41 1c 00 00 80 bf 	mov    DWORD PTR [ecx+0x1c],0xbf800000
  644b74:	89 54 24 04          	mov    DWORD PTR [esp+0x4],edx
  644b78:	d8 41 18             	fadd   DWORD PTR [ecx+0x18]
  644b7b:	d9 59 18             	fstp   DWORD PTR [ecx+0x18]
  644b7e:	e9 5d f7 ff ff       	jmp    0x6442e0
  644b83:	c2 08 00             	ret    0x8
  644b86:	cc                   	int3
  644b87:	cc                   	int3
  644b88:	cc                   	int3
  644b89:	cc                   	int3
  644b8a:	cc                   	int3
  644b8b:	cc                   	int3
  644b8c:	cc                   	int3
  644b8d:	cc                   	int3
  644b8e:	cc                   	int3
  644b8f:	cc                   	int3
  644b90:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  644b94:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  644b98:	56                   	push   esi
  644b99:	8b f1                	mov    esi,ecx
  644b9b:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  644b9f:	89 06                	mov    DWORD PTR [esi],eax
  644ba1:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  644ba5:	52                   	push   edx
  644ba6:	89 4e 04             	mov    DWORD PTR [esi+0x4],ecx
  644ba9:	50                   	push   eax
  644baa:	8b ce                	mov    ecx,esi
  644bac:	c7 46 0c 00 00 00 00 	mov    DWORD PTR [esi+0xc],0x0
  644bb3:	e8 c8 f8 ff ff       	call   0x644480
  644bb8:	8b c6                	mov    eax,esi
  644bba:	5e                   	pop    esi
  644bbb:	c2 10 00             	ret    0x10
  644bbe:	cc                   	int3
  644bbf:	cc                   	int3
  644bc0:	51                   	push   ecx
  644bc1:	53                   	push   ebx
  644bc2:	56                   	push   esi
  644bc3:	8b f1                	mov    esi,ecx
  644bc5:	d9 46 18             	fld    DWORD PTR [esi+0x18]
  644bc8:	33 db                	xor    ebx,ebx
  644bca:	d8 5c 24 14          	fcomp  DWORD PTR [esp+0x14]
  644bce:	df e0                	fnstsw ax
  644bd0:	f6 c4 05             	test   ah,0x5
  644bd3:	0f 8a 97 00 00 00    	jp     0x644c70
  644bd9:	d9 46 1c             	fld    DWORD PTR [esi+0x1c]
  644bdc:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644be2:	df e0                	fnstsw ax
  644be4:	f6 c4 01             	test   ah,0x1
  644be7:	0f 84 83 00 00 00    	je     0x644c70
  644bed:	d9 46 18             	fld    DWORD PTR [esi+0x18]
  644bf0:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  644bf3:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644bf9:	89 44 24 08          	mov    DWORD PTR [esp+0x8],eax
  644bfd:	df e0                	fnstsw ax
  644bff:	f6 c4 05             	test   ah,0x5
  644c02:	7a 05                	jp     0x644c09
  644c04:	89 5e 14             	mov    DWORD PTR [esi+0x14],ebx
  644c07:	eb 10                	jmp    0x644c19
  644c09:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  644c0d:	d8 66 18             	fsub   DWORD PTR [esi+0x18]
  644c10:	d8 4e 10             	fmul   DWORD PTR [esi+0x10]
  644c13:	d8 46 14             	fadd   DWORD PTR [esi+0x14]
  644c16:	d9 5e 14             	fstp   DWORD PTR [esi+0x14]
  644c19:	8b 4e 14             	mov    ecx,DWORD PTR [esi+0x14]
  644c1c:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  644c20:	51                   	push   ecx
  644c21:	52                   	push   edx
  644c22:	8b ce                	mov    ecx,esi
  644c24:	e8 27 f7 ff ff       	call   0x644350
  644c29:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  644c2c:	d9 41 0c             	fld    DWORD PTR [ecx+0xc]
  644c2f:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  644c35:	df e0                	fnstsw ax
  644c37:	f6 c4 01             	test   ah,0x1
  644c3a:	75 2d                	jne    0x644c69
  644c3c:	d9 46 14             	fld    DWORD PTR [esi+0x14]
  644c3f:	d8 59 0c             	fcomp  DWORD PTR [ecx+0xc]
  644c42:	df e0                	fnstsw ax
  644c44:	f6 c4 01             	test   ah,0x1
  644c47:	75 20                	jne    0x644c69
  644c49:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  644c4d:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  644c51:	8b 15 14 04 92 00    	mov    edx,DWORD PTR ds:0x920414
  644c57:	53                   	push   ebx
  644c58:	53                   	push   ebx
  644c59:	50                   	push   eax
  644c5a:	51                   	push   ecx
  644c5b:	52                   	push   edx
  644c5c:	8b ce                	mov    ecx,esi
  644c5e:	e8 5d 0f 00 00       	call   0x645bc0
  644c63:	5e                   	pop    esi
  644c64:	5b                   	pop    ebx
  644c65:	59                   	pop    ecx
  644c66:	c2 08 00             	ret    0x8
  644c69:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  644c6d:	89 46 18             	mov    DWORD PTR [esi+0x18],eax
  644c70:	5e                   	pop    esi
  644c71:	8a c3                	mov    al,bl
  644c73:	5b                   	pop    ebx
  644c74:	59                   	pop    ecx
  644c75:	c2 08 00             	ret    0x8
  644c78:	cc                   	int3
  644c79:	cc                   	int3
  644c7a:	cc                   	int3
  644c7b:	cc                   	int3
  644c7c:	cc                   	int3
  644c7d:	cc                   	int3
  644c7e:	cc                   	int3
  644c7f:	cc                   	int3
  644c80:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  644c84:	53                   	push   ebx
  644c85:	55                   	push   ebp
  644c86:	56                   	push   esi
  644c87:	57                   	push   edi
  644c88:	8b f1                	mov    esi,ecx
  644c8a:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  644c8e:	8b 56 08             	mov    edx,DWORD PTR [esi+0x8]
  644c91:	50                   	push   eax
  644c92:	51                   	push   ecx
  644c93:	52                   	push   edx
  644c94:	8b ce                	mov    ecx,esi
  644c96:	e8 55 f5 fe ff       	call   0x6341f0
  644c9b:	8b 7e 08             	mov    edi,DWORD PTR [esi+0x8]
  644c9e:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  644ca2:	8b 07                	mov    eax,DWORD PTR [edi]
  644ca4:	8d 5f 08             	lea    ebx,[edi+0x8]
  644ca7:	8d 2c 83             	lea    ebp,[ebx+eax*4]
  644caa:	6a 00                	push   0x0
  644cac:	8d 44 24 18          	lea    eax,[esp+0x18]
  644cb0:	50                   	push   eax
  644cb1:	55                   	push   ebp
  644cb2:	53                   	push   ebx
  644cb3:	e8 78 b2 ff ff       	call   0x63ff30
  644cb8:	83 c4 10             	add    esp,0x10
  644cbb:	3b c5                	cmp    eax,ebp
  644cbd:	73 6c                	jae    0x644d2b
  644cbf:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  644cc3:	39 08                	cmp    DWORD PTR [eax],ecx
  644cc5:	75 64                	jne    0x644d2b
  644cc7:	8b 0f                	mov    ecx,DWORD PTR [edi]
  644cc9:	2b c3                	sub    eax,ebx
  644ccb:	c1 f8 02             	sar    eax,0x2
  644cce:	8d 54 41 02          	lea    edx,[ecx+eax*2+0x2]
  644cd2:	8d 3c 97             	lea    edi,[edi+edx*4]
  644cd5:	85 ff                	test   edi,edi
  644cd7:	74 52                	je     0x644d2b
  644cd9:	8b 07                	mov    eax,DWORD PTR [edi]
  644cdb:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  644cdf:	89 46 24             	mov    DWORD PTR [esi+0x24],eax
  644ce2:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  644ce5:	b8 00 00 80 bf       	mov    eax,0xbf800000
  644cea:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  644ced:	89 46 18             	mov    DWORD PTR [esi+0x18],eax
  644cf0:	a1 a4 03 92 00       	mov    eax,ds:0x9203a4
  644cf5:	8b f8                	mov    edi,eax
  644cf7:	40                   	inc    eax
  644cf8:	a3 a4 03 92 00       	mov    ds:0x9203a4,eax
  644cfd:	a1 4c 04 92 00       	mov    eax,ds:0x92044c
  644d02:	89 4e 0c             	mov    DWORD PTR [esi+0xc],ecx
  644d05:	52                   	push   edx
  644d06:	50                   	push   eax
  644d07:	8b ce                	mov    ecx,esi
  644d09:	89 34 bd 48 e1 91 00 	mov    DWORD PTR [edi*4+0x91e148],esi
  644d10:	e8 cb f5 ff ff       	call   0x6442e0
  644d15:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  644d19:	51                   	push   ecx
  644d1a:	57                   	push   edi
  644d1b:	8b ce                	mov    ecx,esi
  644d1d:	e8 9e fe ff ff       	call   0x644bc0
  644d22:	5f                   	pop    edi
  644d23:	5e                   	pop    esi
  644d24:	5d                   	pop    ebp
  644d25:	b0 01                	mov    al,0x1
  644d27:	5b                   	pop    ebx
  644d28:	c2 0c 00             	ret    0xc
  644d2b:	5f                   	pop    edi
  644d2c:	5e                   	pop    esi
  644d2d:	5d                   	pop    ebp
  644d2e:	32 c0                	xor    al,al
  644d30:	5b                   	pop    ebx
  644d31:	c2 0c 00             	ret    0xc
  644d34:	cc                   	int3
  644d35:	cc                   	int3
  644d36:	cc                   	int3
  644d37:	cc                   	int3
  644d38:	cc                   	int3
  644d39:	cc                   	int3
  644d3a:	cc                   	int3
  644d3b:	cc                   	int3
  644d3c:	cc                   	int3
  644d3d:	cc                   	int3
  644d3e:	cc                   	int3
  644d3f:	cc                   	int3
  644d40:	56                   	push   esi
  644d41:	8b f1                	mov    esi,ecx
  644d43:	e8 58 04 ff ff       	call   0x6351a0
  644d48:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  644d4b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  644d52:	8b c6                	mov    eax,esi
  644d54:	5e                   	pop    esi
  644d55:	c3                   	ret
  644d56:	cc                   	int3
  644d57:	cc                   	int3
  644d58:	cc                   	int3
  644d59:	cc                   	int3
  644d5a:	cc                   	int3
  644d5b:	cc                   	int3
  644d5c:	cc                   	int3
  644d5d:	cc                   	int3
  644d5e:	cc                   	int3
  644d5f:	cc                   	int3
  644d60:	56                   	push   esi
  644d61:	8b f1                	mov    esi,ecx
  644d63:	e8 98 06 ff ff       	call   0x635400
  644d68:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644d6b:	85 c0                	test   eax,eax
  644d6d:	74 0f                	je     0x644d7e
  644d6f:	6a 00                	push   0x0
  644d71:	6a 0c                	push   0xc
  644d73:	50                   	push   eax
  644d74:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644d79:	e8 f2 b5 f8 ff       	call   0x5d0370
  644d7e:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644d85:	5e                   	pop    esi
  644d86:	c3                   	ret
  644d87:	cc                   	int3
  644d88:	cc                   	int3
  644d89:	cc                   	int3
  644d8a:	cc                   	int3
  644d8b:	cc                   	int3
  644d8c:	cc                   	int3
  644d8d:	cc                   	int3
  644d8e:	cc                   	int3
  644d8f:	cc                   	int3
  644d90:	56                   	push   esi
  644d91:	8b f1                	mov    esi,ecx
  644d93:	e8 68 06 ff ff       	call   0x635400
  644d98:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644d9b:	85 c0                	test   eax,eax
  644d9d:	74 0f                	je     0x644dae
  644d9f:	6a 00                	push   0x0
  644da1:	6a 0c                	push   0xc
  644da3:	50                   	push   eax
  644da4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644da9:	e8 c2 b5 f8 ff       	call   0x5d0370
  644dae:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644db5:	5e                   	pop    esi
  644db6:	c3                   	ret
  644db7:	cc                   	int3
  644db8:	cc                   	int3
  644db9:	cc                   	int3
  644dba:	cc                   	int3
  644dbb:	cc                   	int3
  644dbc:	cc                   	int3
  644dbd:	cc                   	int3
  644dbe:	cc                   	int3
  644dbf:	cc                   	int3
  644dc0:	56                   	push   esi
  644dc1:	8b f1                	mov    esi,ecx
  644dc3:	e8 88 03 ff ff       	call   0x635150
  644dc8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  644dcb:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  644dd2:	8b c6                	mov    eax,esi
  644dd4:	5e                   	pop    esi
  644dd5:	c3                   	ret
  644dd6:	cc                   	int3
  644dd7:	cc                   	int3
  644dd8:	cc                   	int3
  644dd9:	cc                   	int3
  644dda:	cc                   	int3
  644ddb:	cc                   	int3
  644ddc:	cc                   	int3
  644ddd:	cc                   	int3
  644dde:	cc                   	int3
  644ddf:	cc                   	int3
  644de0:	56                   	push   esi
  644de1:	8b f1                	mov    esi,ecx
  644de3:	e8 68 47 fe ff       	call   0x629550
  644de8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644deb:	85 c0                	test   eax,eax
  644ded:	74 0f                	je     0x644dfe
  644def:	6a 00                	push   0x0
  644df1:	6a 1c                	push   0x1c
  644df3:	50                   	push   eax
  644df4:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644df9:	e8 72 b5 f8 ff       	call   0x5d0370
  644dfe:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644e05:	5e                   	pop    esi
  644e06:	c3                   	ret
  644e07:	cc                   	int3
  644e08:	cc                   	int3
  644e09:	cc                   	int3
  644e0a:	cc                   	int3
  644e0b:	cc                   	int3
  644e0c:	cc                   	int3
  644e0d:	cc                   	int3
  644e0e:	cc                   	int3
  644e0f:	cc                   	int3
  644e10:	56                   	push   esi
  644e11:	8b f1                	mov    esi,ecx
  644e13:	e8 38 47 fe ff       	call   0x629550
  644e18:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  644e1b:	85 c0                	test   eax,eax
  644e1d:	74 0f                	je     0x644e2e
  644e1f:	6a 00                	push   0x0
  644e21:	6a 1c                	push   0x1c
  644e23:	50                   	push   eax
  644e24:	b9 30 5b 92 00       	mov    ecx,0x925b30
  644e29:	e8 42 b5 f8 ff       	call   0x5d0370
  644e2e:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  644e35:	5e                   	pop    esi
  644e36:	c3                   	ret
  644e37:	cc                   	int3
  644e38:	cc                   	int3
  644e39:	cc                   	int3
  644e3a:	cc                   	int3
  644e3b:	cc                   	int3
  644e3c:	cc                   	int3
  644e3d:	cc                   	int3
  644e3e:	cc                   	int3
  644e3f:	cc                   	int3
  644e40:	83 ec 34             	sub    esp,0x34
  644e43:	a1 4c 0e 92 00       	mov    eax,ds:0x920e4c
  644e48:	53                   	push   ebx
  644e49:	55                   	push   ebp
  644e4a:	8b d9                	mov    ebx,ecx
  644e4c:	8b 0d 54 0e 92 00    	mov    ecx,DWORD PTR ds:0x920e54
  644e52:	56                   	push   esi
  644e53:	8d 34 88             	lea    esi,[eax+ecx*4]
  644e56:	33 ed                	xor    ebp,ebp
  644e58:	3b c6                	cmp    eax,esi
  644e5a:	57                   	push   edi
  644e5b:	89 5c 24 14          	mov    DWORD PTR [esp+0x14],ebx
  644e5f:	74 3b                	je     0x644e9c
  644e61:	8b 10                	mov    edx,DWORD PTR [eax]
  644e63:	8b 8a 68 02 00 00    	mov    ecx,DWORD PTR [edx+0x268]
  644e69:	85 c9                	test   ecx,ecx
  644e6b:	7c 28                	jl     0x644e95
  644e6d:	8b 7c 8b 08          	mov    edi,DWORD PTR [ebx+ecx*4+0x8]
  644e71:	85 ff                	test   edi,edi
  644e73:	74 20                	je     0x644e95
  644e75:	80 ba 81 02 00 00 00 	cmp    BYTE PTR [edx+0x281],0x0
  644e7c:	74 17                	je     0x644e95
  644e7e:	85 c9                	test   ecx,ecx
  644e80:	7c 13                	jl     0x644e95
  644e82:	8b ba 6c 02 00 00    	mov    edi,DWORD PTR [edx+0x26c]
  644e88:	85 ff                	test   edi,edi
  644e8a:	7e 09                	jle    0x644e95
  644e8c:	ba 01 00 00 00       	mov    edx,0x1
  644e91:	d3 e2                	shl    edx,cl
  644e93:	0b ea                	or     ebp,edx
  644e95:	83 c0 04             	add    eax,0x4
  644e98:	3b c6                	cmp    eax,esi
  644e9a:	75 c5                	jne    0x644e61
  644e9c:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  644e9f:	33 f6                	xor    esi,esi
  644ea1:	85 c0                	test   eax,eax
  644ea3:	c7 44 24 18 00 00 00 	mov    DWORD PTR [esp+0x18],0x0
  644eaa:	00 
  644eab:	7e 30                	jle    0x644edd
  644ead:	8d 7b 08             	lea    edi,[ebx+0x8]
  644eb0:	8b 0f                	mov    ecx,DWORD PTR [edi]
  644eb2:	85 c9                	test   ecx,ecx
  644eb4:	74 1c                	je     0x644ed2
  644eb6:	8b 01                	mov    eax,DWORD PTR [ecx]
  644eb8:	ff 50 04             	call   DWORD PTR [eax+0x4]
  644ebb:	84 c0                	test   al,al
  644ebd:	75 13                	jne    0x644ed2
  644ebf:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  644ec3:	ba 01 00 00 00       	mov    edx,0x1
  644ec8:	8b ce                	mov    ecx,esi
  644eca:	d3 e2                	shl    edx,cl
  644ecc:	0b c2                	or     eax,edx
  644ece:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  644ed2:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  644ed5:	46                   	inc    esi
  644ed6:	83 c7 04             	add    edi,0x4
  644ed9:	3b f0                	cmp    esi,eax
  644edb:	7c d3                	jl     0x644eb0
  644edd:	8b 5c 24 18          	mov    ebx,DWORD PTR [esp+0x18]
  644ee1:	85 ed                	test   ebp,ebp
  644ee3:	0f 95 c0             	setne  al
  644ee6:	23 dd                	and    ebx,ebp
  644ee8:	f7 db                	neg    ebx
  644eea:	1a db                	sbb    bl,bl
  644eec:	fe c3                	inc    bl
  644eee:	84 c0                	test   al,al
  644ef0:	88 44 24 13          	mov    BYTE PTR [esp+0x13],al
  644ef4:	88 5c 24 12          	mov    BYTE PTR [esp+0x12],bl
  644ef8:	c6 44 24 11 00       	mov    BYTE PTR [esp+0x11],0x0
  644efd:	74 18                	je     0x644f17
  644eff:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  644f03:	8b 48 48             	mov    ecx,DWORD PTR [eax+0x48]
  644f06:	23 cd                	and    ecx,ebp
  644f08:	f7 d9                	neg    ecx
  644f0a:	1a c9                	sbb    cl,cl
  644f0c:	fe c1                	inc    cl
  644f0e:	3a cb                	cmp    cl,bl
  644f10:	74 05                	je     0x644f17
  644f12:	c6 44 24 11 01       	mov    BYTE PTR [esp+0x11],0x1
  644f17:	8b 2d 4c 0e 92 00    	mov    ebp,DWORD PTR ds:0x920e4c
  644f1d:	8b 15 54 0e 92 00    	mov    edx,DWORD PTR ds:0x920e54
  644f23:	8d 44 95 00          	lea    eax,[ebp+edx*4+0x0]
  644f27:	3b e8                	cmp    ebp,eax
  644f29:	0f 84 df 00 00 00    	je     0x64500e
  644f2f:	90                   	nop
  644f30:	8b 75 00             	mov    esi,DWORD PTR [ebp+0x0]
  644f33:	8b be 68 02 00 00    	mov    edi,DWORD PTR [esi+0x268]
  644f39:	85 ff                	test   edi,edi
  644f3b:	0f 8c b3 00 00 00    	jl     0x644ff4
  644f41:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  644f45:	8b 44 b9 08          	mov    eax,DWORD PTR [ecx+edi*4+0x8]
  644f49:	85 c0                	test   eax,eax
  644f4b:	0f 84 a3 00 00 00    	je     0x644ff4
  644f51:	8a 44 24 11          	mov    al,BYTE PTR [esp+0x11]
  644f55:	84 c0                	test   al,al
  644f57:	74 2e                	je     0x644f87
  644f59:	8b 86 6c 02 00 00    	mov    eax,DWORD PTR [esi+0x26c]
  644f5f:	85 c0                	test   eax,eax
  644f61:	7e 24                	jle    0x644f87
  644f63:	85 ff                	test   edi,edi
  644f65:	7c 20                	jl     0x644f87
  644f67:	8d 54 24 20          	lea    edx,[esp+0x20]
  644f6b:	52                   	push   edx
  644f6c:	8b ce                	mov    ecx,esi
  644f6e:	c7 44 24 24 89 00 00 	mov    DWORD PTR [esp+0x24],0x89
  644f75:	00 
  644f76:	c7 44 24 2c 00 00 00 	mov    DWORD PTR [esp+0x2c],0x0
  644f7d:	00 
  644f7e:	89 7c 24 28          	mov    DWORD PTR [esp+0x28],edi
  644f82:	e8 29 f1 ff ff       	call   0x6440b0
  644f87:	8b cf                	mov    ecx,edi
  644f89:	b8 01 00 00 00       	mov    eax,0x1
  644f8e:	d3 e0                	shl    eax,cl
  644f90:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  644f94:	85 c1                	test   ecx,eax
  644f96:	8b 86 68 02 00 00    	mov    eax,DWORD PTR [esi+0x268]
  644f9c:	74 29                	je     0x644fc7
  644f9e:	85 c0                	test   eax,eax
  644fa0:	7c 52                	jl     0x644ff4
  644fa2:	8a 8e 80 02 00 00    	mov    cl,BYTE PTR [esi+0x280]
  644fa8:	84 c9                	test   cl,cl
  644faa:	74 48                	je     0x644ff4
  644fac:	8d 54 24 2c          	lea    edx,[esp+0x2c]
  644fb0:	c7 44 24 2c 88 00 00 	mov    DWORD PTR [esp+0x2c],0x88
  644fb7:	00 
  644fb8:	c7 44 24 34 00 00 00 	mov    DWORD PTR [esp+0x34],0x0
  644fbf:	00 
  644fc0:	89 44 24 30          	mov    DWORD PTR [esp+0x30],eax
  644fc4:	52                   	push   edx
  644fc5:	eb 26                	jmp    0x644fed
  644fc7:	85 c0                	test   eax,eax
  644fc9:	7c 29                	jl     0x644ff4
  644fcb:	80 be 80 02 00 00 01 	cmp    BYTE PTR [esi+0x280],0x1
  644fd2:	74 20                	je     0x644ff4
  644fd4:	89 44 24 3c          	mov    DWORD PTR [esp+0x3c],eax
  644fd8:	8d 44 24 38          	lea    eax,[esp+0x38]
  644fdc:	c7 44 24 38 87 00 00 	mov    DWORD PTR [esp+0x38],0x87
  644fe3:	00 
  644fe4:	c7 44 24 40 00 00 00 	mov    DWORD PTR [esp+0x40],0x0
  644feb:	00 
  644fec:	50                   	push   eax
  644fed:	8b ce                	mov    ecx,esi
  644fef:	e8 bc f0 ff ff       	call   0x6440b0
  644ff4:	8b 0d 4c 0e 92 00    	mov    ecx,DWORD PTR ds:0x920e4c
  644ffa:	8b 15 54 0e 92 00    	mov    edx,DWORD PTR ds:0x920e54
  645000:	83 c5 04             	add    ebp,0x4
  645003:	8d 04 91             	lea    eax,[ecx+edx*4]
  645006:	3b e8                	cmp    ebp,eax
  645008:	0f 85 22 ff ff ff    	jne    0x644f30
  64500e:	8a 44 24 11          	mov    al,BYTE PTR [esp+0x11]
  645012:	84 c0                	test   al,al
  645014:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  645018:	74 76                	je     0x645090
  64501a:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  64501d:	33 ed                	xor    ebp,ebp
  64501f:	85 c9                	test   ecx,ecx
  645021:	7e 6d                	jle    0x645090
  645023:	33 ff                	xor    edi,edi
  645025:	83 c0 08             	add    eax,0x8
  645028:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  64502c:	8d 64 24 00          	lea    esp,[esp+0x0]
  645030:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  645034:	8b 31                	mov    esi,DWORD PTR [ecx]
  645036:	85 f6                	test   esi,esi
  645038:	74 3c                	je     0x645076
  64503a:	8b 16                	mov    edx,DWORD PTR [esi]
  64503c:	8b ce                	mov    ecx,esi
  64503e:	33 db                	xor    ebx,ebx
  645040:	ff 52 14             	call   DWORD PTR [edx+0x14]
  645043:	85 c0                	test   eax,eax
  645045:	7e 2b                	jle    0x645072
  645047:	85 ff                	test   edi,edi
  645049:	7c 1b                	jl     0x645066
  64504b:	8b 06                	mov    eax,DWORD PTR [esi]
  64504d:	8b ce                	mov    ecx,esi
  64504f:	ff 50 14             	call   DWORD PTR [eax+0x14]
  645052:	3b e8                	cmp    ebp,eax
  645054:	7d 10                	jge    0x645066
  645056:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  645059:	03 c7                	add    eax,edi
  64505b:	74 09                	je     0x645066
  64505d:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  645060:	c7 01 00 00 00 00    	mov    DWORD PTR [ecx],0x0
  645066:	8b 16                	mov    edx,DWORD PTR [esi]
  645068:	8b ce                	mov    ecx,esi
  64506a:	43                   	inc    ebx
  64506b:	ff 52 14             	call   DWORD PTR [edx+0x14]
  64506e:	3b d8                	cmp    ebx,eax
  645070:	7c d5                	jl     0x645047
  645072:	8a 5c 24 12          	mov    bl,BYTE PTR [esp+0x12]
  645076:	8b 74 24 1c          	mov    esi,DWORD PTR [esp+0x1c]
  64507a:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  64507e:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  645081:	45                   	inc    ebp
  645082:	83 c6 04             	add    esi,0x4
  645085:	83 c7 10             	add    edi,0x10
  645088:	3b e9                	cmp    ebp,ecx
  64508a:	89 74 24 1c          	mov    DWORD PTR [esp+0x1c],esi
  64508e:	7c a0                	jl     0x645030
  645090:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645094:	89 48 48             	mov    DWORD PTR [eax+0x48],ecx
  645097:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  64509b:	84 c0                	test   al,al
  64509d:	74 11                	je     0x6450b0
  64509f:	84 db                	test   bl,bl
  6450a1:	75 0d                	jne    0x6450b0
  6450a3:	5f                   	pop    edi
  6450a4:	5e                   	pop    esi
  6450a5:	5d                   	pop    ebp
  6450a6:	b8 01 00 00 00       	mov    eax,0x1
  6450ab:	5b                   	pop    ebx
  6450ac:	83 c4 34             	add    esp,0x34
  6450af:	c3                   	ret
  6450b0:	5f                   	pop    edi
  6450b1:	5e                   	pop    esi
  6450b2:	5d                   	pop    ebp
  6450b3:	33 c0                	xor    eax,eax
  6450b5:	5b                   	pop    ebx
  6450b6:	83 c4 34             	add    esp,0x34
  6450b9:	c3                   	ret
  6450ba:	cc                   	int3
  6450bb:	cc                   	int3
  6450bc:	cc                   	int3
  6450bd:	cc                   	int3
  6450be:	cc                   	int3
  6450bf:	cc                   	int3
  6450c0:	53                   	push   ebx
  6450c1:	56                   	push   esi
  6450c2:	8b f1                	mov    esi,ecx
  6450c4:	e8 57 29 fe ff       	call   0x627a20
  6450c9:	84 c0                	test   al,al
  6450cb:	74 08                	je     0x6450d5
  6450cd:	a1 14 5b 92 00       	mov    eax,ds:0x925b14
  6450d2:	89 46 4c             	mov    DWORD PTR [esi+0x4c],eax
  6450d5:	8b ce                	mov    ecx,esi
  6450d7:	e8 64 fd ff ff       	call   0x644e40
  6450dc:	8b 0d 54 0e 92 00    	mov    ecx,DWORD PTR ds:0x920e54
  6450e2:	8a d8                	mov    bl,al
  6450e4:	a1 4c 0e 92 00       	mov    eax,ds:0x920e4c
  6450e9:	8b f0                	mov    esi,eax
  6450eb:	8d 14 88             	lea    edx,[eax+ecx*4]
  6450ee:	3b f2                	cmp    esi,edx
  6450f0:	74 34                	je     0x645126
  6450f2:	84 db                	test   bl,bl
  6450f4:	8b 0e                	mov    ecx,DWORD PTR [esi]
  6450f6:	74 14                	je     0x64510c
  6450f8:	8a 91 81 02 00 00    	mov    dl,BYTE PTR [ecx+0x281]
  6450fe:	84 d2                	test   dl,dl
  645100:	74 14                	je     0x645116
  645102:	8b 91 68 02 00 00    	mov    edx,DWORD PTR [ecx+0x268]
  645108:	85 d2                	test   edx,edx
  64510a:	7c 0a                	jl     0x645116
  64510c:	e8 cf f7 ff ff       	call   0x6448e0
  645111:	a1 4c 0e 92 00       	mov    eax,ds:0x920e4c
  645116:	8b 0d 54 0e 92 00    	mov    ecx,DWORD PTR ds:0x920e54
  64511c:	83 c6 04             	add    esi,0x4
  64511f:	8d 14 88             	lea    edx,[eax+ecx*4]
  645122:	3b f2                	cmp    esi,edx
  645124:	75 cc                	jne    0x6450f2
  645126:	5e                   	pop    esi
  645127:	5b                   	pop    ebx
  645128:	c3                   	ret
  645129:	cc                   	int3
  64512a:	cc                   	int3
  64512b:	cc                   	int3
  64512c:	cc                   	int3
  64512d:	cc                   	int3
  64512e:	cc                   	int3
  64512f:	cc                   	int3
  645130:	56                   	push   esi
  645131:	8b f1                	mov    esi,ecx
  645133:	e8 08 f7 ff ff       	call   0x644840
  645138:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64513d:	74 09                	je     0x645148
  64513f:	56                   	push   esi
  645140:	e8 bb d9 00 00       	call   0x652b00
  645145:	83 c4 04             	add    esp,0x4
  645148:	8b c6                	mov    eax,esi
  64514a:	5e                   	pop    esi
  64514b:	c2 04 00             	ret    0x4
  64514e:	cc                   	int3
  64514f:	cc                   	int3
  645150:	56                   	push   esi
  645151:	8b f1                	mov    esi,ecx
  645153:	e8 b8 f9 ff ff       	call   0x644b10
  645158:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64515d:	74 09                	je     0x645168
  64515f:	56                   	push   esi
  645160:	e8 9b d9 00 00       	call   0x652b00
  645165:	83 c4 04             	add    esp,0x4
  645168:	8b c6                	mov    eax,esi
  64516a:	5e                   	pop    esi
  64516b:	c2 04 00             	ret    0x4
  64516e:	cc                   	int3
  64516f:	cc                   	int3
  645170:	56                   	push   esi
  645171:	8b f1                	mov    esi,ecx
  645173:	e8 68 f9 ff ff       	call   0x644ae0
  645178:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64517d:	74 13                	je     0x645192
  64517f:	85 f6                	test   esi,esi
  645181:	74 0f                	je     0x645192
  645183:	6a 00                	push   0x0
  645185:	6a 0c                	push   0xc
  645187:	56                   	push   esi
  645188:	b9 30 5b 92 00       	mov    ecx,0x925b30
  64518d:	e8 de b1 f8 ff       	call   0x5d0370
  645192:	8b c6                	mov    eax,esi
  645194:	5e                   	pop    esi
  645195:	c2 04 00             	ret    0x4
  645198:	cc                   	int3
  645199:	cc                   	int3
  64519a:	cc                   	int3
  64519b:	cc                   	int3
  64519c:	cc                   	int3
  64519d:	cc                   	int3
  64519e:	cc                   	int3
  64519f:	cc                   	int3
  6451a0:	6a ff                	push   0xffffffff
  6451a2:	68 c3 9c 87 00       	push   0x879cc3
  6451a7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6451ad:	50                   	push   eax
  6451ae:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6451b5:	51                   	push   ecx
  6451b6:	53                   	push   ebx
  6451b7:	55                   	push   ebp
  6451b8:	56                   	push   esi
  6451b9:	8b f1                	mov    esi,ecx
  6451bb:	57                   	push   edi
  6451bc:	8d 7e 0c             	lea    edi,[esi+0xc]
  6451bf:	6a 00                	push   0x0
  6451c1:	8b cf                	mov    ecx,edi
  6451c3:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  6451c7:	e8 94 34 f9 ff       	call   0x5d8660
  6451cc:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  6451d0:	85 c0                	test   eax,eax
  6451d2:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  6451d9:	00 
  6451da:	75 08                	jne    0x6451e4
  6451dc:	8b c6                	mov    eax,esi
  6451de:	f7 d8                	neg    eax
  6451e0:	1b c0                	sbb    eax,eax
  6451e2:	23 c7                	and    eax,edi
  6451e4:	50                   	push   eax
  6451e5:	8b ce                	mov    ecx,esi
  6451e7:	e8 f4 e9 ff ff       	call   0x643be0
  6451ec:	8b 44 24 2c          	mov    eax,DWORD PTR [esp+0x2c]
  6451f0:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  6451f4:	89 4e 20             	mov    DWORD PTR [esi+0x20],ecx
  6451f7:	c7 06 c8 7e 8a 00    	mov    DWORD PTR [esi],0x8a7ec8
  6451fd:	89 46 1c             	mov    DWORD PTR [esi+0x1c],eax
  645200:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  645203:	89 56 28             	mov    DWORD PTR [esi+0x28],edx
  645206:	c6 46 2c 00          	mov    BYTE PTR [esi+0x2c],0x0
  64520a:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  64520d:	68 b0 7e 8a 00       	push   0x8a7eb0
  645212:	c1 e2 06             	shl    edx,0x6
  645215:	8d 6c 88 08          	lea    ebp,[eax+ecx*4+0x8]
  645219:	52                   	push   edx
  64521a:	b9 30 5b 92 00       	mov    ecx,0x925b30
  64521f:	c6 44 24 24 01       	mov    BYTE PTR [esp+0x24],0x1
  645224:	e8 a7 d7 f8 ff       	call   0x5d29d0
  645229:	8b 5c 24 34          	mov    ebx,DWORD PTR [esp+0x34]
  64522d:	8b f8                	mov    edi,eax
  64522f:	85 ff                	test   edi,edi
  645231:	74 1e                	je     0x645251
  645233:	8b 45 00             	mov    eax,DWORD PTR [ebp+0x0]
  645236:	89 47 04             	mov    DWORD PTR [edi+0x4],eax
  645239:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  64523d:	53                   	push   ebx
  64523e:	50                   	push   eax
  64523f:	8b cf                	mov    ecx,edi
  645241:	89 37                	mov    DWORD PTR [edi],esi
  645243:	c7 47 0c 00 00 00 00 	mov    DWORD PTR [edi+0xc],0x0
  64524a:	e8 31 f2 ff ff       	call   0x644480
  64524f:	eb 02                	jmp    0x645253
  645251:	33 ff                	xor    edi,edi
  645253:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645256:	89 7e 24             	mov    DWORD PTR [esi+0x24],edi
  645259:	bf 01 00 00 00       	mov    edi,0x1
  64525e:	3b c7                	cmp    eax,edi
  645260:	76 45                	jbe    0x6452a7
  645262:	c7 44 24 24 40 00 00 	mov    DWORD PTR [esp+0x24],0x40
  645269:	00 
  64526a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  645270:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  645273:	03 4c 24 24          	add    ecx,DWORD PTR [esp+0x24]
  645277:	74 1b                	je     0x645294
  645279:	8b 44 bd 00          	mov    eax,DWORD PTR [ebp+edi*4+0x0]
  64527d:	8b 54 24 30          	mov    edx,DWORD PTR [esp+0x30]
  645281:	53                   	push   ebx
  645282:	52                   	push   edx
  645283:	89 31                	mov    DWORD PTR [ecx],esi
  645285:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  645288:	c7 41 0c 00 00 00 00 	mov    DWORD PTR [ecx+0xc],0x0
  64528f:	e8 ec f1 ff ff       	call   0x644480
  645294:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  645298:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  64529b:	47                   	inc    edi
  64529c:	83 c1 40             	add    ecx,0x40
  64529f:	3b f8                	cmp    edi,eax
  6452a1:	89 4c 24 24          	mov    DWORD PTR [esp+0x24],ecx
  6452a5:	72 c9                	jb     0x645270
  6452a7:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  6452ab:	5f                   	pop    edi
  6452ac:	8b c6                	mov    eax,esi
  6452ae:	5e                   	pop    esi
  6452af:	5d                   	pop    ebp
  6452b0:	5b                   	pop    ebx
  6452b1:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6452b8:	83 c4 10             	add    esp,0x10
  6452bb:	c2 14 00             	ret    0x14
  6452be:	cc                   	int3
  6452bf:	cc                   	int3
  6452c0:	85 c9                	test   ecx,ecx
  6452c2:	74 06                	je     0x6452ca
  6452c4:	8b 01                	mov    eax,DWORD PTR [ecx]
  6452c6:	6a 01                	push   0x1
  6452c8:	ff 10                	call   DWORD PTR [eax]
  6452ca:	c3                   	ret
  6452cb:	cc                   	int3
  6452cc:	cc                   	int3
  6452cd:	cc                   	int3
  6452ce:	cc                   	int3
  6452cf:	cc                   	int3
  6452d0:	8b 41 1c             	mov    eax,DWORD PTR [ecx+0x1c]
  6452d3:	85 c0                	test   eax,eax
  6452d5:	74 03                	je     0x6452da
  6452d7:	8b 00                	mov    eax,DWORD PTR [eax]
  6452d9:	c3                   	ret
  6452da:	33 c0                	xor    eax,eax
  6452dc:	c3                   	ret
  6452dd:	cc                   	int3
  6452de:	cc                   	int3
  6452df:	cc                   	int3
  6452e0:	8b 41 20             	mov    eax,DWORD PTR [ecx+0x20]
  6452e3:	c3                   	ret
  6452e4:	cc                   	int3
  6452e5:	cc                   	int3
  6452e6:	cc                   	int3
  6452e7:	cc                   	int3
  6452e8:	cc                   	int3
  6452e9:	cc                   	int3
  6452ea:	cc                   	int3
  6452eb:	cc                   	int3
  6452ec:	cc                   	int3
  6452ed:	cc                   	int3
  6452ee:	cc                   	int3
  6452ef:	cc                   	int3
  6452f0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  6452f4:	89 41 20             	mov    DWORD PTR [ecx+0x20],eax
  6452f7:	c2 04 00             	ret    0x4
  6452fa:	cc                   	int3
  6452fb:	cc                   	int3
  6452fc:	cc                   	int3
  6452fd:	cc                   	int3
  6452fe:	cc                   	int3
  6452ff:	cc                   	int3
  645300:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  645303:	c3                   	ret
  645304:	cc                   	int3
  645305:	cc                   	int3
  645306:	cc                   	int3
  645307:	cc                   	int3
  645308:	cc                   	int3
  645309:	cc                   	int3
  64530a:	cc                   	int3
  64530b:	cc                   	int3
  64530c:	cc                   	int3
  64530d:	cc                   	int3
  64530e:	cc                   	int3
  64530f:	cc                   	int3
  645310:	8b 41 1c             	mov    eax,DWORD PTR [ecx+0x1c]
  645313:	85 c0                	test   eax,eax
  645315:	74 10                	je     0x645327
  645317:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  64531b:	3b 51 28             	cmp    edx,DWORD PTR [ecx+0x28]
  64531e:	73 07                	jae    0x645327
  645320:	8b 44 90 08          	mov    eax,DWORD PTR [eax+edx*4+0x8]
  645324:	c2 04 00             	ret    0x4
  645327:	33 c0                	xor    eax,eax
  645329:	c2 04 00             	ret    0x4
  64532c:	cc                   	int3
  64532d:	cc                   	int3
  64532e:	cc                   	int3
  64532f:	cc                   	int3
  645330:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  645334:	3b 41 28             	cmp    eax,DWORD PTR [ecx+0x28]
  645337:	73 0b                	jae    0x645344
  645339:	8b 51 24             	mov    edx,DWORD PTR [ecx+0x24]
  64533c:	c1 e0 06             	shl    eax,0x6
  64533f:	03 c2                	add    eax,edx
  645341:	c2 04 00             	ret    0x4
  645344:	33 c0                	xor    eax,eax
  645346:	c2 04 00             	ret    0x4
  645349:	cc                   	int3
  64534a:	cc                   	int3
  64534b:	cc                   	int3
  64534c:	cc                   	int3
  64534d:	cc                   	int3
  64534e:	cc                   	int3
  64534f:	cc                   	int3
  645350:	8a 44 24 04          	mov    al,BYTE PTR [esp+0x4]
  645354:	88 41 2c             	mov    BYTE PTR [ecx+0x2c],al
  645357:	c2 04 00             	ret    0x4
  64535a:	cc                   	int3
  64535b:	cc                   	int3
  64535c:	cc                   	int3
  64535d:	cc                   	int3
  64535e:	cc                   	int3
  64535f:	cc                   	int3
  645360:	8b 41 1c             	mov    eax,DWORD PTR [ecx+0x1c]
  645363:	85 c0                	test   eax,eax
  645365:	53                   	push   ebx
  645366:	56                   	push   esi
  645367:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  64536b:	74 05                	je     0x645372
  64536d:	03 c6                	add    eax,esi
  64536f:	89 41 1c             	mov    DWORD PTR [ecx+0x1c],eax
  645372:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  645375:	33 db                	xor    ebx,ebx
  645377:	85 c0                	test   eax,eax
  645379:	76 3b                	jbe    0x6453b6
  64537b:	57                   	push   edi
  64537c:	33 ff                	xor    edi,edi
  64537e:	8b ff                	mov    edi,edi
  645380:	8b 41 24             	mov    eax,DWORD PTR [ecx+0x24]
  645383:	8b 54 38 04          	mov    edx,DWORD PTR [eax+edi*1+0x4]
  645387:	03 c7                	add    eax,edi
  645389:	85 d2                	test   edx,edx
  64538b:	74 1d                	je     0x6453aa
  64538d:	03 d6                	add    edx,esi
  64538f:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  645392:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  645395:	85 d2                	test   edx,edx
  645397:	74 05                	je     0x64539e
  645399:	03 d6                	add    edx,esi
  64539b:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  64539e:	8b 50 0c             	mov    edx,DWORD PTR [eax+0xc]
  6453a1:	85 d2                	test   edx,edx
  6453a3:	74 05                	je     0x6453aa
  6453a5:	03 d6                	add    edx,esi
  6453a7:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  6453aa:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  6453ad:	43                   	inc    ebx
  6453ae:	83 c7 40             	add    edi,0x40
  6453b1:	3b d8                	cmp    ebx,eax
  6453b3:	72 cb                	jb     0x645380
  6453b5:	5f                   	pop    edi
  6453b6:	5e                   	pop    esi
  6453b7:	5b                   	pop    ebx
  6453b8:	c2 04 00             	ret    0x4
  6453bb:	cc                   	int3
  6453bc:	cc                   	int3
  6453bd:	cc                   	int3
  6453be:	cc                   	int3
  6453bf:	cc                   	int3
  6453c0:	57                   	push   edi
  6453c1:	8b 79 28             	mov    edi,DWORD PTR [ecx+0x28]
  6453c4:	32 c0                	xor    al,al
  6453c6:	33 d2                	xor    edx,edx
  6453c8:	85 ff                	test   edi,edi
  6453ca:	76 1e                	jbe    0x6453ea
  6453cc:	56                   	push   esi
  6453cd:	33 f6                	xor    esi,esi
  6453cf:	53                   	push   ebx
  6453d0:	84 c0                	test   al,al
  6453d2:	75 14                	jne    0x6453e8
  6453d4:	8b 41 24             	mov    eax,DWORD PTR [ecx+0x24]
  6453d7:	8b 5c 30 0c          	mov    ebx,DWORD PTR [eax+esi*1+0xc]
  6453db:	85 db                	test   ebx,ebx
  6453dd:	0f 95 c0             	setne  al
  6453e0:	42                   	inc    edx
  6453e1:	83 c6 40             	add    esi,0x40
  6453e4:	3b d7                	cmp    edx,edi
  6453e6:	72 e8                	jb     0x6453d0
  6453e8:	5b                   	pop    ebx
  6453e9:	5e                   	pop    esi
  6453ea:	5f                   	pop    edi
  6453eb:	c3                   	ret
  6453ec:	cc                   	int3
  6453ed:	cc                   	int3
  6453ee:	cc                   	int3
  6453ef:	cc                   	int3
  6453f0:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  6453f3:	57                   	push   edi
  6453f4:	33 ff                	xor    edi,edi
  6453f6:	85 c0                	test   eax,eax
  6453f8:	76 40                	jbe    0x64543a
  6453fa:	56                   	push   esi
  6453fb:	33 f6                	xor    esi,esi
  6453fd:	8d 49 00             	lea    ecx,[ecx+0x0]
  645400:	8b 41 24             	mov    eax,DWORD PTR [ecx+0x24]
  645403:	03 c6                	add    eax,esi
  645405:	33 d2                	xor    edx,edx
  645407:	89 50 30             	mov    DWORD PTR [eax+0x30],edx
  64540a:	89 50 34             	mov    DWORD PTR [eax+0x34],edx
  64540d:	89 50 38             	mov    DWORD PTR [eax+0x38],edx
  645410:	89 50 3c             	mov    DWORD PTR [eax+0x3c],edx
  645413:	8b 50 24             	mov    edx,DWORD PTR [eax+0x24]
  645416:	89 50 28             	mov    DWORD PTR [eax+0x28],edx
  645419:	8b 50 0c             	mov    edx,DWORD PTR [eax+0xc]
  64541c:	85 d2                	test   edx,edx
  64541e:	74 05                	je     0x645425
  645420:	d9 42 0c             	fld    DWORD PTR [edx+0xc]
  645423:	eb 06                	jmp    0x64542b
  645425:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  64542b:	d9 58 2c             	fstp   DWORD PTR [eax+0x2c]
  64542e:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  645431:	47                   	inc    edi
  645432:	83 c6 40             	add    esi,0x40
  645435:	3b f8                	cmp    edi,eax
  645437:	72 c7                	jb     0x645400
  645439:	5e                   	pop    esi
  64543a:	5f                   	pop    edi
  64543b:	c3                   	ret
  64543c:	cc                   	int3
  64543d:	cc                   	int3
  64543e:	cc                   	int3
  64543f:	cc                   	int3
  645440:	56                   	push   esi
  645441:	8b f1                	mov    esi,ecx
  645443:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645446:	57                   	push   edi
  645447:	33 ff                	xor    edi,edi
  645449:	85 c0                	test   eax,eax
  64544b:	76 4e                	jbe    0x64549b
  64544d:	53                   	push   ebx
  64544e:	55                   	push   ebp
  64544f:	8b 6c 24 1c          	mov    ebp,DWORD PTR [esp+0x1c]
  645453:	33 db                	xor    ebx,ebx
  645455:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  645458:	8b 15 a4 03 92 00    	mov    edx,DWORD PTR ds:0x9203a4
  64545e:	03 cb                	add    ecx,ebx
  645460:	33 c0                	xor    eax,eax
  645462:	85 d2                	test   edx,edx
  645464:	76 0e                	jbe    0x645474
  645466:	39 0c 85 48 e1 91 00 	cmp    DWORD PTR [eax*4+0x91e148],ecx
  64546d:	74 08                	je     0x645477
  64546f:	40                   	inc    eax
  645470:	3b c2                	cmp    eax,edx
  645472:	72 f2                	jb     0x645466
  645474:	83 c8 ff             	or     eax,0xffffffff
  645477:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  64547b:	55                   	push   ebp
  64547c:	52                   	push   edx
  64547d:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  645481:	52                   	push   edx
  645482:	50                   	push   eax
  645483:	a1 0c 04 92 00       	mov    eax,ds:0x92040c
  645488:	50                   	push   eax
  645489:	e8 32 07 00 00       	call   0x645bc0
  64548e:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645491:	47                   	inc    edi
  645492:	83 c3 40             	add    ebx,0x40
  645495:	3b f8                	cmp    edi,eax
  645497:	72 bc                	jb     0x645455
  645499:	5d                   	pop    ebp
  64549a:	5b                   	pop    ebx
  64549b:	5f                   	pop    edi
  64549c:	5e                   	pop    esi
  64549d:	c2 0c 00             	ret    0xc
  6454a0:	56                   	push   esi
  6454a1:	8b f1                	mov    esi,ecx
  6454a3:	8b 4e 1c             	mov    ecx,DWORD PTR [esi+0x1c]
  6454a6:	85 c9                	test   ecx,ecx
  6454a8:	74 18                	je     0x6454c2
  6454aa:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  6454ae:	57                   	push   edi
  6454af:	8b 3e                	mov    edi,DWORD PTR [esi]
  6454b1:	50                   	push   eax
  6454b2:	e8 19 00 00 00       	call   0x6454d0
  6454b7:	50                   	push   eax
  6454b8:	8b ce                	mov    ecx,esi
  6454ba:	ff 57 24             	call   DWORD PTR [edi+0x24]
  6454bd:	5f                   	pop    edi
  6454be:	5e                   	pop    esi
  6454bf:	c2 04 00             	ret    0x4
  6454c2:	33 c0                	xor    eax,eax
  6454c4:	5e                   	pop    esi
  6454c5:	c2 04 00             	ret    0x4
  6454c8:	cc                   	int3
  6454c9:	cc                   	int3
  6454ca:	cc                   	int3
  6454cb:	cc                   	int3
  6454cc:	cc                   	int3
  6454cd:	cc                   	int3
  6454ce:	cc                   	int3
  6454cf:	cc                   	int3
  6454d0:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  6454d3:	56                   	push   esi
  6454d4:	57                   	push   edi
  6454d5:	8d 71 08             	lea    esi,[ecx+0x8]
  6454d8:	6a 00                	push   0x0
  6454da:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  6454de:	51                   	push   ecx
  6454df:	8d 3c 86             	lea    edi,[esi+eax*4]
  6454e2:	57                   	push   edi
  6454e3:	56                   	push   esi
  6454e4:	e8 47 aa ff ff       	call   0x63ff30
  6454e9:	83 c4 10             	add    esp,0x10
  6454ec:	3b c7                	cmp    eax,edi
  6454ee:	73 12                	jae    0x645502
  6454f0:	8b 10                	mov    edx,DWORD PTR [eax]
  6454f2:	3b 54 24 0c          	cmp    edx,DWORD PTR [esp+0xc]
  6454f6:	75 0a                	jne    0x645502
  6454f8:	2b c6                	sub    eax,esi
  6454fa:	5f                   	pop    edi
  6454fb:	c1 f8 02             	sar    eax,0x2
  6454fe:	5e                   	pop    esi
  6454ff:	c2 04 00             	ret    0x4
  645502:	5f                   	pop    edi
  645503:	83 c8 ff             	or     eax,0xffffffff
  645506:	5e                   	pop    esi
  645507:	c2 04 00             	ret    0x4
  64550a:	cc                   	int3
  64550b:	cc                   	int3
  64550c:	cc                   	int3
  64550d:	cc                   	int3
  64550e:	cc                   	int3
  64550f:	cc                   	int3
  645510:	56                   	push   esi
  645511:	8b f1                	mov    esi,ecx
  645513:	e8 28 00 00 00       	call   0x645540
  645518:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  64551d:	74 13                	je     0x645532
  64551f:	85 f6                	test   esi,esi
  645521:	74 0f                	je     0x645532
  645523:	6a 00                	push   0x0
  645525:	6a 30                	push   0x30
  645527:	56                   	push   esi
  645528:	b9 30 5b 92 00       	mov    ecx,0x925b30
  64552d:	e8 3e ae f8 ff       	call   0x5d0370
  645532:	8b c6                	mov    eax,esi
  645534:	5e                   	pop    esi
  645535:	c2 04 00             	ret    0x4
  645538:	cc                   	int3
  645539:	cc                   	int3
  64553a:	cc                   	int3
  64553b:	cc                   	int3
  64553c:	cc                   	int3
  64553d:	cc                   	int3
  64553e:	cc                   	int3
  64553f:	cc                   	int3
  645540:	6a ff                	push   0xffffffff
  645542:	68 ff 9c 87 00       	push   0x879cff
  645547:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  64554d:	50                   	push   eax
  64554e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  645555:	83 ec 08             	sub    esp,0x8
  645558:	56                   	push   esi
  645559:	8b f1                	mov    esi,ecx
  64555b:	57                   	push   edi
  64555c:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  645560:	c7 06 c8 7e 8a 00    	mov    DWORD PTR [esi],0x8a7ec8
  645566:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645569:	33 ff                	xor    edi,edi
  64556b:	85 c0                	test   eax,eax
  64556d:	c7 44 24 18 01 00 00 	mov    DWORD PTR [esp+0x18],0x1
  645574:	00 
  645575:	76 1f                	jbe    0x645596
  645577:	53                   	push   ebx
  645578:	33 db                	xor    ebx,ebx
  64557a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  645580:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  645583:	03 cb                	add    ecx,ebx
  645585:	e8 46 eb fe ff       	call   0x6340d0
  64558a:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  64558d:	47                   	inc    edi
  64558e:	83 c3 40             	add    ebx,0x40
  645591:	3b f8                	cmp    edi,eax
  645593:	72 eb                	jb     0x645580
  645595:	5b                   	pop    ebx
  645596:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645599:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  64559c:	68 b0 7e 8a 00       	push   0x8a7eb0
  6455a1:	c1 e0 06             	shl    eax,0x6
  6455a4:	50                   	push   eax
  6455a5:	51                   	push   ecx
  6455a6:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6455ab:	e8 c0 ad f8 ff       	call   0x5d0370
  6455b0:	8b ce                	mov    ecx,esi
  6455b2:	c6 44 24 18 00       	mov    BYTE PTR [esp+0x18],0x0
  6455b7:	e8 a4 e5 ff ff       	call   0x643b60
  6455bc:	8d 4e 0c             	lea    ecx,[esi+0xc]
  6455bf:	c7 44 24 18 ff ff ff 	mov    DWORD PTR [esp+0x18],0xffffffff
  6455c6:	ff 
  6455c7:	e8 14 04 f9 ff       	call   0x5d59e0
  6455cc:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  6455d0:	5f                   	pop    edi
  6455d1:	5e                   	pop    esi
  6455d2:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6455d9:	83 c4 14             	add    esp,0x14
  6455dc:	c3                   	ret
  6455dd:	cc                   	int3
  6455de:	cc                   	int3
  6455df:	cc                   	int3
  6455e0:	83 ec 10             	sub    esp,0x10
  6455e3:	8b 51 28             	mov    edx,DWORD PTR [ecx+0x28]
  6455e6:	33 c0                	xor    eax,eax
  6455e8:	3b d0                	cmp    edx,eax
  6455ea:	89 4c 24 08          	mov    DWORD PTR [esp+0x8],ecx
  6455ee:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  6455f2:	0f 86 2c 01 00 00    	jbe    0x645724
  6455f8:	53                   	push   ebx
  6455f9:	55                   	push   ebp
  6455fa:	56                   	push   esi
  6455fb:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  6455ff:	57                   	push   edi
  645600:	8b 59 24             	mov    ebx,DWORD PTR [ecx+0x24]
  645603:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  645607:	8b 44 13 04          	mov    eax,DWORD PTR [ebx+edx*1+0x4]
  64560b:	03 da                	add    ebx,edx
  64560d:	85 c0                	test   eax,eax
  64560f:	0f 84 ec 00 00 00    	je     0x645701
  645615:	8b 43 0c             	mov    eax,DWORD PTR [ebx+0xc]
  645618:	85 c0                	test   eax,eax
  64561a:	74 3d                	je     0x645659
  64561c:	8b 0d a4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203a4
  645622:	33 c0                	xor    eax,eax
  645624:	85 c9                	test   ecx,ecx
  645626:	76 16                	jbe    0x64563e
  645628:	eb 06                	jmp    0x645630
  64562a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  645630:	39 1c 85 48 e1 91 00 	cmp    DWORD PTR [eax*4+0x91e148],ebx
  645637:	74 08                	je     0x645641
  645639:	40                   	inc    eax
  64563a:	3b c1                	cmp    eax,ecx
  64563c:	72 f2                	jb     0x645630
  64563e:	83 c8 ff             	or     eax,0xffffffff
  645641:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  645645:	8b 15 0c 04 92 00    	mov    edx,DWORD PTR ds:0x92040c
  64564b:	6a 00                	push   0x0
  64564d:	6a 01                	push   0x1
  64564f:	51                   	push   ecx
  645650:	50                   	push   eax
  645651:	52                   	push   edx
  645652:	8b cb                	mov    ecx,ebx
  645654:	e8 67 05 00 00       	call   0x645bc0
  645659:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  64565d:	8b 73 04             	mov    esi,DWORD PTR [ebx+0x4]
  645660:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  645664:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  645667:	6a 00                	push   0x0
  645669:	8d 7e 0c             	lea    edi,[esi+0xc]
  64566c:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  645670:	51                   	push   ecx
  645671:	8d 2c 87             	lea    ebp,[edi+eax*4]
  645674:	55                   	push   ebp
  645675:	57                   	push   edi
  645676:	e8 b5 a8 ff ff       	call   0x63ff30
  64567b:	83 c4 10             	add    esp,0x10
  64567e:	3b c5                	cmp    eax,ebp
  645680:	73 18                	jae    0x64569a
  645682:	8b 10                	mov    edx,DWORD PTR [eax]
  645684:	3b 54 24 28          	cmp    edx,DWORD PTR [esp+0x28]
  645688:	75 10                	jne    0x64569a
  64568a:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  64568d:	2b c7                	sub    eax,edi
  64568f:	c1 f8 02             	sar    eax,0x2
  645692:	03 c1                	add    eax,ecx
  645694:	8b 44 86 0c          	mov    eax,DWORD PTR [esi+eax*4+0xc]
  645698:	eb 02                	jmp    0x64569c
  64569a:	33 c0                	xor    eax,eax
  64569c:	85 c0                	test   eax,eax
  64569e:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  6456a1:	75 53                	jne    0x6456f6
  6456a3:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6456a6:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  6456aa:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  6456ad:	6a 00                	push   0x0
  6456af:	8d 7e 0c             	lea    edi,[esi+0xc]
  6456b2:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  6456b6:	51                   	push   ecx
  6456b7:	8d 2c 87             	lea    ebp,[edi+eax*4]
  6456ba:	55                   	push   ebp
  6456bb:	57                   	push   edi
  6456bc:	e8 6f a8 ff ff       	call   0x63ff30
  6456c1:	83 c4 10             	add    esp,0x10
  6456c4:	3b c5                	cmp    eax,ebp
  6456c6:	73 21                	jae    0x6456e9
  6456c8:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  6456cc:	39 10                	cmp    DWORD PTR [eax],edx
  6456ce:	75 19                	jne    0x6456e9
  6456d0:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  6456d3:	2b c7                	sub    eax,edi
  6456d5:	c1 f8 02             	sar    eax,0x2
  6456d8:	03 c1                	add    eax,ecx
  6456da:	8b 44 86 0c          	mov    eax,DWORD PTR [esi+eax*4+0xc]
  6456de:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  6456e1:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6456e4:	89 43 20             	mov    DWORD PTR [ebx+0x20],eax
  6456e7:	eb 14                	jmp    0x6456fd
  6456e9:	33 c0                	xor    eax,eax
  6456eb:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  6456ee:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6456f1:	89 43 20             	mov    DWORD PTR [ebx+0x20],eax
  6456f4:	eb 07                	jmp    0x6456fd
  6456f6:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  6456fa:	89 4b 20             	mov    DWORD PTR [ebx+0x20],ecx
  6456fd:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645701:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  645705:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  645709:	8b 51 28             	mov    edx,DWORD PTR [ecx+0x28]
  64570c:	40                   	inc    eax
  64570d:	83 c6 40             	add    esi,0x40
  645710:	3b c2                	cmp    eax,edx
  645712:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  645716:	89 74 24 10          	mov    DWORD PTR [esp+0x10],esi
  64571a:	0f 82 e0 fe ff ff    	jb     0x645600
  645720:	5f                   	pop    edi
  645721:	5e                   	pop    esi
  645722:	5d                   	pop    ebp
  645723:	5b                   	pop    ebx
  645724:	83 c4 10             	add    esp,0x10
  645727:	c2 08 00             	ret    0x8
  64572a:	cc                   	int3
  64572b:	cc                   	int3
  64572c:	cc                   	int3
  64572d:	cc                   	int3
  64572e:	cc                   	int3
  64572f:	cc                   	int3
  645730:	83 ec 14             	sub    esp,0x14
  645733:	56                   	push   esi
  645734:	8b 71 28             	mov    esi,DWORD PTR [ecx+0x28]
  645737:	33 d2                	xor    edx,edx
  645739:	32 c0                	xor    al,al
  64573b:	3b f2                	cmp    esi,edx
  64573d:	89 4c 24 0c          	mov    DWORD PTR [esp+0xc],ecx
  645741:	88 44 24 07          	mov    BYTE PTR [esp+0x7],al
  645745:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  645749:	0f 86 9d 00 00 00    	jbe    0x6457ec
  64574f:	53                   	push   ebx
  645750:	55                   	push   ebp
  645751:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  645755:	57                   	push   edi
  645756:	eb 08                	jmp    0x645760
  645758:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  64575f:	90                   	nop
  645760:	8b 59 24             	mov    ebx,DWORD PTR [ecx+0x24]
  645763:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  645767:	8b 74 13 0c          	mov    esi,DWORD PTR [ebx+edx*1+0xc]
  64576b:	03 da                	add    ebx,edx
  64576d:	85 f6                	test   esi,esi
  64576f:	74 55                	je     0x6457c6
  645771:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  645774:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  645778:	6a 00                	push   0x0
  64577a:	8d 7e 10             	lea    edi,[esi+0x10]
  64577d:	8d 54 24 24          	lea    edx,[esp+0x24]
  645781:	52                   	push   edx
  645782:	8d 2c 8f             	lea    ebp,[edi+ecx*4]
  645785:	55                   	push   ebp
  645786:	57                   	push   edi
  645787:	89 44 24 30          	mov    DWORD PTR [esp+0x30],eax
  64578b:	e8 a0 a7 ff ff       	call   0x63ff30
  645790:	83 c4 10             	add    esp,0x10
  645793:	3b c5                	cmp    eax,ebp
  645795:	73 0f                	jae    0x6457a6
  645797:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  64579b:	39 08                	cmp    DWORD PTR [eax],ecx
  64579d:	75 07                	jne    0x6457a6
  64579f:	2b c7                	sub    eax,edi
  6457a1:	c1 f8 02             	sar    eax,0x2
  6457a4:	eb 03                	jmp    0x6457a9
  6457a6:	83 c8 ff             	or     eax,0xffffffff
  6457a9:	3b 46 04             	cmp    eax,DWORD PTR [esi+0x4]
  6457ac:	73 14                	jae    0x6457c2
  6457ae:	8b 54 24 2c          	mov    edx,DWORD PTR [esp+0x2c]
  6457b2:	52                   	push   edx
  6457b3:	50                   	push   eax
  6457b4:	6a 01                	push   0x1
  6457b6:	8b cb                	mov    ecx,ebx
  6457b8:	e8 73 e9 fe ff       	call   0x634130
  6457bd:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  6457c2:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  6457c6:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  6457ca:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  6457ce:	8b 51 28             	mov    edx,DWORD PTR [ecx+0x28]
  6457d1:	40                   	inc    eax
  6457d2:	83 c6 40             	add    esi,0x40
  6457d5:	3b c2                	cmp    eax,edx
  6457d7:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  6457db:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  6457df:	0f 82 7b ff ff ff    	jb     0x645760
  6457e5:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  6457e9:	5f                   	pop    edi
  6457ea:	5d                   	pop    ebp
  6457eb:	5b                   	pop    ebx
  6457ec:	5e                   	pop    esi
  6457ed:	83 c4 14             	add    esp,0x14
  6457f0:	c2 08 00             	ret    0x8
  6457f3:	cc                   	int3
  6457f4:	cc                   	int3
  6457f5:	cc                   	int3
  6457f6:	cc                   	int3
  6457f7:	cc                   	int3
  6457f8:	cc                   	int3
  6457f9:	cc                   	int3
  6457fa:	cc                   	int3
  6457fb:	cc                   	int3
  6457fc:	cc                   	int3
  6457fd:	cc                   	int3
  6457fe:	cc                   	int3
  6457ff:	cc                   	int3
  645800:	53                   	push   ebx
  645801:	56                   	push   esi
  645802:	8b f1                	mov    esi,ecx
  645804:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645807:	33 db                	xor    ebx,ebx
  645809:	85 c0                	test   eax,eax
  64580b:	76 3f                	jbe    0x64584c
  64580d:	55                   	push   ebp
  64580e:	8b 6c 24 14          	mov    ebp,DWORD PTR [esp+0x14]
  645812:	57                   	push   edi
  645813:	33 ff                	xor    edi,edi
  645815:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  645818:	d9 44 39 1c          	fld    DWORD PTR [ecx+edi*1+0x1c]
  64581c:	03 cf                	add    ecx,edi
  64581e:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  645824:	df e0                	fnstsw ax
  645826:	f6 c4 01             	test   ah,0x1
  645829:	74 14                	je     0x64583f
  64582b:	8b 15 24 04 92 00    	mov    edx,DWORD PTR ds:0x920424
  645831:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  645835:	55                   	push   ebp
  645836:	52                   	push   edx
  645837:	89 41 1c             	mov    DWORD PTR [ecx+0x1c],eax
  64583a:	e8 a1 ea ff ff       	call   0x6442e0
  64583f:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645842:	43                   	inc    ebx
  645843:	83 c7 40             	add    edi,0x40
  645846:	3b d8                	cmp    ebx,eax
  645848:	72 cb                	jb     0x645815
  64584a:	5f                   	pop    edi
  64584b:	5d                   	pop    ebp
  64584c:	5e                   	pop    esi
  64584d:	5b                   	pop    ebx
  64584e:	c2 08 00             	ret    0x8
  645851:	cc                   	int3
  645852:	cc                   	int3
  645853:	cc                   	int3
  645854:	cc                   	int3
  645855:	cc                   	int3
  645856:	cc                   	int3
  645857:	cc                   	int3
  645858:	cc                   	int3
  645859:	cc                   	int3
  64585a:	cc                   	int3
  64585b:	cc                   	int3
  64585c:	cc                   	int3
  64585d:	cc                   	int3
  64585e:	cc                   	int3
  64585f:	cc                   	int3
  645860:	53                   	push   ebx
  645861:	56                   	push   esi
  645862:	8b f1                	mov    esi,ecx
  645864:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645867:	33 db                	xor    ebx,ebx
  645869:	85 c0                	test   eax,eax
  64586b:	76 4b                	jbe    0x6458b8
  64586d:	55                   	push   ebp
  64586e:	8b 6c 24 14          	mov    ebp,DWORD PTR [esp+0x14]
  645872:	57                   	push   edi
  645873:	33 ff                	xor    edi,edi
  645875:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  645878:	d9 44 39 1c          	fld    DWORD PTR [ecx+edi*1+0x1c]
  64587c:	03 cf                	add    ecx,edi
  64587e:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  645884:	df e0                	fnstsw ax
  645886:	f6 c4 01             	test   ah,0x1
  645889:	75 20                	jne    0x6458ab
  64588b:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  64588f:	a1 30 04 92 00       	mov    eax,ds:0x920430
  645894:	d8 61 1c             	fsub   DWORD PTR [ecx+0x1c]
  645897:	55                   	push   ebp
  645898:	50                   	push   eax
  645899:	c7 41 1c 00 00 80 bf 	mov    DWORD PTR [ecx+0x1c],0xbf800000
  6458a0:	d8 41 18             	fadd   DWORD PTR [ecx+0x18]
  6458a3:	d9 59 18             	fstp   DWORD PTR [ecx+0x18]
  6458a6:	e8 35 ea ff ff       	call   0x6442e0
  6458ab:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  6458ae:	43                   	inc    ebx
  6458af:	83 c7 40             	add    edi,0x40
  6458b2:	3b d8                	cmp    ebx,eax
  6458b4:	72 bf                	jb     0x645875
  6458b6:	5f                   	pop    edi
  6458b7:	5d                   	pop    ebp
  6458b8:	5e                   	pop    esi
  6458b9:	5b                   	pop    ebx
  6458ba:	c2 08 00             	ret    0x8
  6458bd:	cc                   	int3
  6458be:	cc                   	int3
  6458bf:	cc                   	int3
  6458c0:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  6458c4:	d8 1d a8 03 92 00    	fcomp  DWORD PTR ds:0x9203a8
  6458ca:	df e0                	fnstsw ax
  6458cc:	f6 c4 41             	test   ah,0x41
  6458cf:	7b 37                	jnp    0x645908
  6458d1:	a1 a4 03 92 00       	mov    eax,ds:0x9203a4
  6458d6:	56                   	push   esi
  6458d7:	33 f6                	xor    esi,esi
  6458d9:	85 c0                	test   eax,eax
  6458db:	76 21                	jbe    0x6458fe
  6458dd:	57                   	push   edi
  6458de:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  6458e2:	8b 0c b5 48 e1 91 00 	mov    ecx,DWORD PTR [esi*4+0x91e148]
  6458e9:	57                   	push   edi
  6458ea:	56                   	push   esi
  6458eb:	e8 d0 f2 ff ff       	call   0x644bc0
  6458f0:	84 c0                	test   al,al
  6458f2:	75 01                	jne    0x6458f5
  6458f4:	46                   	inc    esi
  6458f5:	3b 35 a4 03 92 00    	cmp    esi,DWORD PTR ds:0x9203a4
  6458fb:	72 e5                	jb     0x6458e2
  6458fd:	5f                   	pop    edi
  6458fe:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  645902:	a3 a8 03 92 00       	mov    ds:0x9203a8,eax
  645907:	5e                   	pop    esi
  645908:	c3                   	ret
  645909:	cc                   	int3
  64590a:	cc                   	int3
  64590b:	cc                   	int3
  64590c:	cc                   	int3
  64590d:	cc                   	int3
  64590e:	cc                   	int3
  64590f:	cc                   	int3
  645910:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  645914:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  64591a:	df e0                	fnstsw ax
  64591c:	f6 c4 41             	test   ah,0x41
  64591f:	7b 14                	jnp    0x645935
  645921:	d9 05 a8 03 92 00    	fld    DWORD PTR ds:0x9203a8
  645927:	51                   	push   ecx
  645928:	d8 44 24 08          	fadd   DWORD PTR [esp+0x8]
  64592c:	d9 1c 24             	fstp   DWORD PTR [esp]
  64592f:	e8 8c ff ff ff       	call   0x6458c0
  645934:	59                   	pop    ecx
  645935:	c3                   	ret
  645936:	cc                   	int3
  645937:	cc                   	int3
  645938:	cc                   	int3
  645939:	cc                   	int3
  64593a:	cc                   	int3
  64593b:	cc                   	int3
  64593c:	cc                   	int3
  64593d:	cc                   	int3
  64593e:	cc                   	int3
  64593f:	cc                   	int3
  645940:	6a ff                	push   0xffffffff
  645942:	68 1f 9d 87 00       	push   0x879d1f
  645947:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  64594d:	50                   	push   eax
  64594e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  645955:	51                   	push   ecx
  645956:	56                   	push   esi
  645957:	57                   	push   edi
  645958:	6a 00                	push   0x0
  64595a:	6a 30                	push   0x30
  64595c:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645961:	e8 6a d0 f8 ff       	call   0x5d29d0
  645966:	89 44 24 08          	mov    DWORD PTR [esp+0x8],eax
  64596a:	85 c0                	test   eax,eax
  64596c:	8b 7c 24 28          	mov    edi,DWORD PTR [esp+0x28]
  645970:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  645977:	00 
  645978:	74 2b                	je     0x6459a5
  64597a:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  64597e:	f6 41 04 02          	test   BYTE PTR [ecx+0x4],0x2
  645982:	8b 51 0c             	mov    edx,DWORD PTR [ecx+0xc]
  645985:	74 02                	je     0x645989
  645987:	03 d1                	add    edx,ecx
  645989:	8b 4c 24 2c          	mov    ecx,DWORD PTR [esp+0x2c]
  64598d:	51                   	push   ecx
  64598e:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  645992:	57                   	push   edi
  645993:	52                   	push   edx
  645994:	8b 54 24 2c          	mov    edx,DWORD PTR [esp+0x2c]
  645998:	52                   	push   edx
  645999:	51                   	push   ecx
  64599a:	8b c8                	mov    ecx,eax
  64599c:	e8 ff f7 ff ff       	call   0x6451a0
  6459a1:	8b f0                	mov    esi,eax
  6459a3:	eb 02                	jmp    0x6459a7
  6459a5:	33 f6                	xor    esi,esi
  6459a7:	a1 60 04 92 00       	mov    eax,ds:0x920460
  6459ac:	8b 16                	mov    edx,DWORD PTR [esi]
  6459ae:	6a 02                	push   0x2
  6459b0:	6a 00                	push   0x0
  6459b2:	57                   	push   edi
  6459b3:	50                   	push   eax
  6459b4:	8b ce                	mov    ecx,esi
  6459b6:	c7 44 24 24 ff ff ff 	mov    DWORD PTR [esp+0x24],0xffffffff
  6459bd:	ff 
  6459be:	ff 52 34             	call   DWORD PTR [edx+0x34]
  6459c1:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  6459c5:	5f                   	pop    edi
  6459c6:	8b c6                	mov    eax,esi
  6459c8:	5e                   	pop    esi
  6459c9:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6459d0:	83 c4 10             	add    esp,0x10
  6459d3:	c3                   	ret
  6459d4:	cc                   	int3
  6459d5:	cc                   	int3
  6459d6:	cc                   	int3
  6459d7:	cc                   	int3
  6459d8:	cc                   	int3
  6459d9:	cc                   	int3
  6459da:	cc                   	int3
  6459db:	cc                   	int3
  6459dc:	cc                   	int3
  6459dd:	cc                   	int3
  6459de:	cc                   	int3
  6459df:	cc                   	int3
  6459e0:	51                   	push   ecx
  6459e1:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6459e5:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  6459e9:	51                   	push   ecx
  6459ea:	8d 54 24 04          	lea    edx,[esp+0x4]
  6459ee:	52                   	push   edx
  6459ef:	b9 18 04 92 00       	mov    ecx,0x920418
  6459f4:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  6459f8:	e8 03 dc ff ff       	call   0x643600
  6459fd:	8b 04 24             	mov    eax,DWORD PTR [esp]
  645a00:	3b 05 1c 04 92 00    	cmp    eax,DWORD PTR ds:0x92041c
  645a06:	74 26                	je     0x645a2e
  645a08:	8b 40 10             	mov    eax,DWORD PTR [eax+0x10]
  645a0b:	85 c0                	test   eax,eax
  645a0d:	74 1f                	je     0x645a2e
  645a0f:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645a13:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  645a17:	51                   	push   ecx
  645a18:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  645a1c:	52                   	push   edx
  645a1d:	50                   	push   eax
  645a1e:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  645a22:	50                   	push   eax
  645a23:	51                   	push   ecx
  645a24:	e8 17 ff ff ff       	call   0x645940
  645a29:	83 c4 14             	add    esp,0x14
  645a2c:	59                   	pop    ecx
  645a2d:	c3                   	ret
  645a2e:	33 c0                	xor    eax,eax
  645a30:	59                   	pop    ecx
  645a31:	c3                   	ret
  645a32:	cc                   	int3
  645a33:	cc                   	int3
  645a34:	cc                   	int3
  645a35:	cc                   	int3
  645a36:	cc                   	int3
  645a37:	cc                   	int3
  645a38:	cc                   	int3
  645a39:	cc                   	int3
  645a3a:	cc                   	int3
  645a3b:	cc                   	int3
  645a3c:	cc                   	int3
  645a3d:	cc                   	int3
  645a3e:	cc                   	int3
  645a3f:	cc                   	int3
  645a40:	51                   	push   ecx
  645a41:	56                   	push   esi
  645a42:	8b f1                	mov    esi,ecx
  645a44:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  645a47:	85 c0                	test   eax,eax
  645a49:	c6 44 24 07 00       	mov    BYTE PTR [esp+0x7],0x0
  645a4e:	0f 84 39 01 00 00    	je     0x645b8d
  645a54:	53                   	push   ebx
  645a55:	8b 5c 24 14          	mov    ebx,DWORD PTR [esp+0x14]
  645a59:	57                   	push   edi
  645a5a:	8b 7c 24 20          	mov    edi,DWORD PTR [esp+0x20]
  645a5e:	83 ff 04             	cmp    edi,0x4
  645a61:	75 13                	jne    0x645a76
  645a63:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  645a66:	85 c0                	test   eax,eax
  645a68:	74 26                	je     0x645a90
  645a6a:	6a 00                	push   0x0
  645a6c:	6a 01                	push   0x1
  645a6e:	53                   	push   ebx
  645a6f:	e8 1c e6 fe ff       	call   0x634090
  645a74:	eb 13                	jmp    0x645a89
  645a76:	83 ff 03             	cmp    edi,0x3
  645a79:	75 0e                	jne    0x645a89
  645a7b:	8b 46 30             	mov    eax,DWORD PTR [esi+0x30]
  645a7e:	85 c0                	test   eax,eax
  645a80:	74 07                	je     0x645a89
  645a82:	8b ce                	mov    ecx,esi
  645a84:	e8 e7 1b fe ff       	call   0x627670
  645a89:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  645a8c:	85 c0                	test   eax,eax
  645a8e:	75 2a                	jne    0x645aba
  645a90:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  645a94:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  645a98:	50                   	push   eax
  645a99:	53                   	push   ebx
  645a9a:	51                   	push   ecx
  645a9b:	8b ce                	mov    ecx,esi
  645a9d:	e8 de f1 ff ff       	call   0x644c80
  645aa2:	84 c0                	test   al,al
  645aa4:	0f 84 e1 00 00 00    	je     0x645b8b
  645aaa:	5f                   	pop    edi
  645aab:	c6 44 24 0b 01       	mov    BYTE PTR [esp+0xb],0x1
  645ab0:	8a 44 24 0b          	mov    al,BYTE PTR [esp+0xb]
  645ab4:	5b                   	pop    ebx
  645ab5:	5e                   	pop    esi
  645ab6:	59                   	pop    ecx
  645ab7:	c2 10 00             	ret    0x10
  645aba:	85 ff                	test   edi,edi
  645abc:	0f 84 c9 00 00 00    	je     0x645b8b
  645ac2:	83 ff 01             	cmp    edi,0x1
  645ac5:	75 05                	jne    0x645acc
  645ac7:	8b 46 30             	mov    eax,DWORD PTR [esi+0x30]
  645aca:	eb 0c                	jmp    0x645ad8
  645acc:	83 ff 02             	cmp    edi,0x2
  645acf:	0f 85 b6 00 00 00    	jne    0x645b8b
  645ad5:	8b 46 3c             	mov    eax,DWORD PTR [esi+0x3c]
  645ad8:	85 c0                	test   eax,eax
  645ada:	0f 85 ab 00 00 00    	jne    0x645b8b
  645ae0:	8b 46 30             	mov    eax,DWORD PTR [esi+0x30]
  645ae3:	8d 4e 30             	lea    ecx,[esi+0x30]
  645ae6:	33 db                	xor    ebx,ebx
  645ae8:	85 c0                	test   eax,eax
  645aea:	74 14                	je     0x645b00
  645aec:	8b c1                	mov    eax,ecx
  645aee:	8b ff                	mov    edi,edi
  645af0:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  645af3:	83 c0 04             	add    eax,0x4
  645af6:	43                   	inc    ebx
  645af7:	85 d2                	test   edx,edx
  645af9:	75 f5                	jne    0x645af0
  645afb:	83 39 00             	cmp    DWORD PTR [ecx],0x0
  645afe:	75 05                	jne    0x645b05
  645b00:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  645b03:	eb 03                	jmp    0x645b08
  645b05:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  645b08:	55                   	push   ebp
  645b09:	8b 6e 04             	mov    ebp,DWORD PTR [esi+0x4]
  645b0c:	50                   	push   eax
  645b0d:	8b cd                	mov    ecx,ebp
  645b0f:	e8 3c de ff ff       	call   0x643950
  645b14:	8b f8                	mov    edi,eax
  645b16:	85 ff                	test   edi,edi
  645b18:	75 0d                	jne    0x645b27
  645b1a:	8b 55 04             	mov    edx,DWORD PTR [ebp+0x4]
  645b1d:	52                   	push   edx
  645b1e:	8b cd                	mov    ecx,ebp
  645b20:	e8 2b de ff ff       	call   0x643950
  645b25:	8b f8                	mov    edi,eax
  645b27:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  645b2b:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645b2f:	50                   	push   eax
  645b30:	51                   	push   ecx
  645b31:	57                   	push   edi
  645b32:	8b ce                	mov    ecx,esi
  645b34:	e8 b7 e6 fe ff       	call   0x6341f0
  645b39:	8b e8                	mov    ebp,eax
  645b3b:	55                   	push   ebp
  645b3c:	8b cf                	mov    ecx,edi
  645b3e:	e8 5d de ff ff       	call   0x6439a0
  645b43:	85 c0                	test   eax,eax
  645b45:	74 43                	je     0x645b8a
  645b47:	89 6c 9e 30          	mov    DWORD PTR [esi+ebx*4+0x30],ebp
  645b4b:	8b 10                	mov    edx,DWORD PTR [eax]
  645b4d:	89 56 28             	mov    DWORD PTR [esi+0x28],edx
  645b50:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  645b53:	d9 41 0c             	fld    DWORD PTR [ecx+0xc]
  645b56:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  645b5c:	df e0                	fnstsw ax
  645b5e:	f6 c4 01             	test   ah,0x1
  645b61:	75 1a                	jne    0x645b7d
  645b63:	d9 41 0c             	fld    DWORD PTR [ecx+0xc]
  645b66:	5d                   	pop    ebp
  645b67:	d8 46 2c             	fadd   DWORD PTR [esi+0x2c]
  645b6a:	5f                   	pop    edi
  645b6b:	c6 44 24 0b 01       	mov    BYTE PTR [esp+0xb],0x1
  645b70:	8a 44 24 0b          	mov    al,BYTE PTR [esp+0xb]
  645b74:	5b                   	pop    ebx
  645b75:	d9 5e 2c             	fstp   DWORD PTR [esi+0x2c]
  645b78:	5e                   	pop    esi
  645b79:	59                   	pop    ecx
  645b7a:	c2 10 00             	ret    0x10
  645b7d:	a1 64 59 8f 00       	mov    eax,ds:0x8f5964
  645b82:	89 46 2c             	mov    DWORD PTR [esi+0x2c],eax
  645b85:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  645b8a:	5d                   	pop    ebp
  645b8b:	5f                   	pop    edi
  645b8c:	5b                   	pop    ebx
  645b8d:	8a 44 24 07          	mov    al,BYTE PTR [esp+0x7]
  645b91:	5e                   	pop    esi
  645b92:	59                   	pop    ecx
  645b93:	c2 10 00             	ret    0x10
  645b96:	cc                   	int3
  645b97:	cc                   	int3
  645b98:	cc                   	int3
  645b99:	cc                   	int3
  645b9a:	cc                   	int3
  645b9b:	cc                   	int3
  645b9c:	cc                   	int3
  645b9d:	cc                   	int3
  645b9e:	cc                   	int3
  645b9f:	cc                   	int3
  645ba0:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  645ba4:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  645ba8:	50                   	push   eax
  645ba9:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  645bad:	52                   	push   edx
  645bae:	8b 15 58 04 92 00    	mov    edx,DWORD PTR ds:0x920458
  645bb4:	50                   	push   eax
  645bb5:	52                   	push   edx
  645bb6:	e8 85 fe ff ff       	call   0x645a40
  645bbb:	c2 0c 00             	ret    0xc
  645bbe:	cc                   	int3
  645bbf:	cc                   	int3
  645bc0:	8a 44 24 10          	mov    al,BYTE PTR [esp+0x10]
  645bc4:	53                   	push   ebx
  645bc5:	55                   	push   ebp
  645bc6:	56                   	push   esi
  645bc7:	32 db                	xor    bl,bl
  645bc9:	33 f6                	xor    esi,esi
  645bcb:	84 c0                	test   al,al
  645bcd:	8b e9                	mov    ebp,ecx
  645bcf:	74 27                	je     0x645bf8
  645bd1:	89 75 30             	mov    DWORD PTR [ebp+0x30],esi
  645bd4:	89 75 34             	mov    DWORD PTR [ebp+0x34],esi
  645bd7:	89 75 38             	mov    DWORD PTR [ebp+0x38],esi
  645bda:	89 75 3c             	mov    DWORD PTR [ebp+0x3c],esi
  645bdd:	8b 45 24             	mov    eax,DWORD PTR [ebp+0x24]
  645be0:	89 45 28             	mov    DWORD PTR [ebp+0x28],eax
  645be3:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  645be6:	3b c6                	cmp    eax,esi
  645be8:	74 05                	je     0x645bef
  645bea:	d9 40 0c             	fld    DWORD PTR [eax+0xc]
  645bed:	eb 06                	jmp    0x645bf5
  645bef:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  645bf5:	d9 5d 2c             	fstp   DWORD PTR [ebp+0x2c]
  645bf8:	39 75 0c             	cmp    DWORD PTR [ebp+0xc],esi
  645bfb:	0f 84 8c 00 00 00    	je     0x645c8d
  645c01:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  645c05:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  645c09:	51                   	push   ecx
  645c0a:	52                   	push   edx
  645c0b:	8b cd                	mov    ecx,ebp
  645c0d:	e8 ce e6 ff ff       	call   0x6442e0
  645c12:	8b 4d 0c             	mov    ecx,DWORD PTR [ebp+0xc]
  645c15:	d9 41 0c             	fld    DWORD PTR [ecx+0xc]
  645c18:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  645c1e:	df e0                	fnstsw ax
  645c20:	f6 c4 05             	test   ah,0x5
  645c23:	7a 05                	jp     0x645c2a
  645c25:	89 75 2c             	mov    DWORD PTR [ebp+0x2c],esi
  645c28:	eb 09                	jmp    0x645c33
  645c2a:	d9 45 2c             	fld    DWORD PTR [ebp+0x2c]
  645c2d:	d8 61 0c             	fsub   DWORD PTR [ecx+0xc]
  645c30:	d9 5d 2c             	fstp   DWORD PTR [ebp+0x2c]
  645c33:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  645c37:	8b 1d a4 03 92 00    	mov    ebx,DWORD PTR ds:0x9203a4
  645c3d:	3b c3                	cmp    eax,ebx
  645c3f:	c7 45 1c 00 00 80 bf 	mov    DWORD PTR [ebp+0x1c],0xbf800000
  645c46:	89 75 0c             	mov    DWORD PTR [ebp+0xc],esi
  645c49:	73 30                	jae    0x645c7b
  645c4b:	8d 53 ff             	lea    edx,[ebx-0x1]
  645c4e:	3b c2                	cmp    eax,edx
  645c50:	73 18                	jae    0x645c6a
  645c52:	57                   	push   edi
  645c53:	8b ca                	mov    ecx,edx
  645c55:	2b c8                	sub    ecx,eax
  645c57:	8d 3c 85 48 e1 91 00 	lea    edi,[eax*4+0x91e148]
  645c5e:	8d 34 85 4c e1 91 00 	lea    esi,[eax*4+0x91e14c]
  645c65:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  645c67:	33 f6                	xor    esi,esi
  645c69:	5f                   	pop    edi
  645c6a:	89 34 9d 44 e1 91 00 	mov    DWORD PTR [ebx*4+0x91e144],esi
  645c71:	89 15 a4 03 92 00    	mov    DWORD PTR ds:0x9203a4,edx
  645c77:	b3 01                	mov    bl,0x1
  645c79:	eb 02                	jmp    0x645c7d
  645c7b:	32 db                	xor    bl,bl
  645c7d:	8b 45 24             	mov    eax,DWORD PTR [ebp+0x24]
  645c80:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645c84:	50                   	push   eax
  645c85:	51                   	push   ecx
  645c86:	8b cd                	mov    ecx,ebp
  645c88:	e8 f3 e5 ff ff       	call   0x644280
  645c8d:	39 75 30             	cmp    DWORD PTR [ebp+0x30],esi
  645c90:	74 35                	je     0x645cc7
  645c92:	33 c9                	xor    ecx,ecx
  645c94:	8d 45 40             	lea    eax,[ebp+0x40]
  645c97:	be 04 00 00 00       	mov    esi,0x4
  645c9c:	8d 64 24 00          	lea    esp,[esp+0x0]
  645ca0:	8b 50 fc             	mov    edx,DWORD PTR [eax-0x4]
  645ca3:	83 e8 04             	sub    eax,0x4
  645ca6:	4e                   	dec    esi
  645ca7:	89 08                	mov    DWORD PTR [eax],ecx
  645ca9:	8b ca                	mov    ecx,edx
  645cab:	75 f3                	jne    0x645ca0
  645cad:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  645cb1:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645cb5:	50                   	push   eax
  645cb6:	51                   	push   ecx
  645cb7:	52                   	push   edx
  645cb8:	8b cd                	mov    ecx,ebp
  645cba:	e8 c1 ef ff ff       	call   0x644c80
  645cbf:	5e                   	pop    esi
  645cc0:	5d                   	pop    ebp
  645cc1:	8a c3                	mov    al,bl
  645cc3:	5b                   	pop    ebx
  645cc4:	c2 14 00             	ret    0x14
  645cc7:	89 75 2c             	mov    DWORD PTR [ebp+0x2c],esi
  645cca:	5e                   	pop    esi
  645ccb:	5d                   	pop    ebp
  645ccc:	8a c3                	mov    al,bl
  645cce:	5b                   	pop    ebx
  645ccf:	c2 14 00             	ret    0x14
  645cd2:	cc                   	int3
  645cd3:	cc                   	int3
  645cd4:	cc                   	int3
  645cd5:	cc                   	int3
  645cd6:	cc                   	int3
  645cd7:	cc                   	int3
  645cd8:	cc                   	int3
  645cd9:	cc                   	int3
  645cda:	cc                   	int3
  645cdb:	cc                   	int3
  645cdc:	cc                   	int3
  645cdd:	cc                   	int3
  645cde:	cc                   	int3
  645cdf:	cc                   	int3
  645ce0:	56                   	push   esi
  645ce1:	8b f1                	mov    esi,ecx
  645ce3:	83 3e 00             	cmp    DWORD PTR [esi],0x0
  645ce6:	74 3a                	je     0x645d22
  645ce8:	8b 0d a4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203a4
  645cee:	33 c0                	xor    eax,eax
  645cf0:	85 c9                	test   ecx,ecx
  645cf2:	76 0e                	jbe    0x645d02
  645cf4:	39 34 85 48 e1 91 00 	cmp    DWORD PTR [eax*4+0x91e148],esi
  645cfb:	74 08                	je     0x645d05
  645cfd:	40                   	inc    eax
  645cfe:	3b c1                	cmp    eax,ecx
  645d00:	72 f2                	jb     0x645cf4
  645d02:	83 c8 ff             	or     eax,0xffffffff
  645d05:	8b 4e 18             	mov    ecx,DWORD PTR [esi+0x18]
  645d08:	8b 15 28 04 92 00    	mov    edx,DWORD PTR ds:0x920428
  645d0e:	6a 00                	push   0x0
  645d10:	6a 01                	push   0x1
  645d12:	51                   	push   ecx
  645d13:	50                   	push   eax
  645d14:	52                   	push   edx
  645d15:	8b ce                	mov    ecx,esi
  645d17:	e8 a4 fe ff ff       	call   0x645bc0
  645d1c:	c7 06 00 00 00 00    	mov    DWORD PTR [esi],0x0
  645d22:	5e                   	pop    esi
  645d23:	c3                   	ret
  645d24:	cc                   	int3
  645d25:	cc                   	int3
  645d26:	cc                   	int3
  645d27:	cc                   	int3
  645d28:	cc                   	int3
  645d29:	cc                   	int3
  645d2a:	cc                   	int3
  645d2b:	cc                   	int3
  645d2c:	cc                   	int3
  645d2d:	cc                   	int3
  645d2e:	cc                   	int3
  645d2f:	cc                   	int3
  645d30:	56                   	push   esi
  645d31:	8b f1                	mov    esi,ecx
  645d33:	e8 68 f4 fe ff       	call   0x6351a0
  645d38:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  645d3b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  645d42:	8b c6                	mov    eax,esi
  645d44:	5e                   	pop    esi
  645d45:	c3                   	ret
  645d46:	cc                   	int3
  645d47:	cc                   	int3
  645d48:	cc                   	int3
  645d49:	cc                   	int3
  645d4a:	cc                   	int3
  645d4b:	cc                   	int3
  645d4c:	cc                   	int3
  645d4d:	cc                   	int3
  645d4e:	cc                   	int3
  645d4f:	cc                   	int3
  645d50:	56                   	push   esi
  645d51:	8b f1                	mov    esi,ecx
  645d53:	e8 38 f0 ff ff       	call   0x644d90
  645d58:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  645d5d:	74 13                	je     0x645d72
  645d5f:	85 f6                	test   esi,esi
  645d61:	74 0f                	je     0x645d72
  645d63:	6a 00                	push   0x0
  645d65:	6a 0c                	push   0xc
  645d67:	56                   	push   esi
  645d68:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645d6d:	e8 fe a5 f8 ff       	call   0x5d0370
  645d72:	8b c6                	mov    eax,esi
  645d74:	5e                   	pop    esi
  645d75:	c2 04 00             	ret    0x4
  645d78:	cc                   	int3
  645d79:	cc                   	int3
  645d7a:	cc                   	int3
  645d7b:	cc                   	int3
  645d7c:	cc                   	int3
  645d7d:	cc                   	int3
  645d7e:	cc                   	int3
  645d7f:	cc                   	int3
  645d80:	56                   	push   esi
  645d81:	8b f1                	mov    esi,ecx
  645d83:	e8 c8 f3 fe ff       	call   0x635150
  645d88:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  645d8b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  645d92:	8b c6                	mov    eax,esi
  645d94:	5e                   	pop    esi
  645d95:	c3                   	ret
  645d96:	cc                   	int3
  645d97:	cc                   	int3
  645d98:	cc                   	int3
  645d99:	cc                   	int3
  645d9a:	cc                   	int3
  645d9b:	cc                   	int3
  645d9c:	cc                   	int3
  645d9d:	cc                   	int3
  645d9e:	cc                   	int3
  645d9f:	cc                   	int3
  645da0:	56                   	push   esi
  645da1:	8b f1                	mov    esi,ecx
  645da3:	e8 68 f0 ff ff       	call   0x644e10
  645da8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  645dad:	74 13                	je     0x645dc2
  645daf:	85 f6                	test   esi,esi
  645db1:	74 0f                	je     0x645dc2
  645db3:	6a 00                	push   0x0
  645db5:	6a 0c                	push   0xc
  645db7:	56                   	push   esi
  645db8:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645dbd:	e8 ae a5 f8 ff       	call   0x5d0370
  645dc2:	8b c6                	mov    eax,esi
  645dc4:	5e                   	pop    esi
  645dc5:	c2 04 00             	ret    0x4
  645dc8:	cc                   	int3
  645dc9:	cc                   	int3
  645dca:	cc                   	int3
  645dcb:	cc                   	int3
  645dcc:	cc                   	int3
  645dcd:	cc                   	int3
  645dce:	cc                   	int3
  645dcf:	cc                   	int3
  645dd0:	6a ff                	push   0xffffffff
  645dd2:	68 3f 9d 87 00       	push   0x879d3f
  645dd7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  645ddd:	50                   	push   eax
  645dde:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  645de5:	83 ec 08             	sub    esp,0x8
  645de8:	53                   	push   ebx
  645de9:	55                   	push   ebp
  645dea:	56                   	push   esi
  645deb:	57                   	push   edi
  645dec:	8d 69 08             	lea    ebp,[ecx+0x8]
  645def:	c7 44 24 10 08 00 00 	mov    DWORD PTR [esp+0x10],0x8
  645df6:	00 
  645df7:	33 db                	xor    ebx,ebx
  645df9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  645e00:	8b 75 00             	mov    esi,DWORD PTR [ebp+0x0]
  645e03:	3b f3                	cmp    esi,ebx
  645e05:	74 56                	je     0x645e5d
  645e07:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  645e0a:	8b 01                	mov    eax,DWORD PTR [ecx]
  645e0c:	89 09                	mov    DWORD PTR [ecx],ecx
  645e0e:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  645e11:	89 49 04             	mov    DWORD PTR [ecx+0x4],ecx
  645e14:	3b 46 04             	cmp    eax,DWORD PTR [esi+0x4]
  645e17:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  645e1a:	74 1b                	je     0x645e37
  645e1c:	8d 64 24 00          	lea    esp,[esp+0x0]
  645e20:	8b 38                	mov    edi,DWORD PTR [eax]
  645e22:	53                   	push   ebx
  645e23:	6a 1c                	push   0x1c
  645e25:	50                   	push   eax
  645e26:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645e2b:	e8 40 a5 f8 ff       	call   0x5d0370
  645e30:	3b 7e 04             	cmp    edi,DWORD PTR [esi+0x4]
  645e33:	8b c7                	mov    eax,edi
  645e35:	75 e9                	jne    0x645e20
  645e37:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  645e3a:	3b c3                	cmp    eax,ebx
  645e3c:	74 0e                	je     0x645e4c
  645e3e:	53                   	push   ebx
  645e3f:	6a 1c                	push   0x1c
  645e41:	50                   	push   eax
  645e42:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645e47:	e8 24 a5 f8 ff       	call   0x5d0370
  645e4c:	53                   	push   ebx
  645e4d:	6a 0c                	push   0xc
  645e4f:	56                   	push   esi
  645e50:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645e55:	89 5e 04             	mov    DWORD PTR [esi+0x4],ebx
  645e58:	e8 13 a5 f8 ff       	call   0x5d0370
  645e5d:	53                   	push   ebx
  645e5e:	6a 0c                	push   0xc
  645e60:	b9 30 5b 92 00       	mov    ecx,0x925b30
  645e65:	e8 66 cb f8 ff       	call   0x5d29d0
  645e6a:	8b f0                	mov    esi,eax
  645e6c:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  645e70:	3b f3                	cmp    esi,ebx
  645e72:	89 5c 24 20          	mov    DWORD PTR [esp+0x20],ebx
  645e76:	74 0f                	je     0x645e87
  645e78:	8b ce                	mov    ecx,esi
  645e7a:	e8 d1 f2 fe ff       	call   0x635150
  645e7f:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  645e82:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  645e85:	eb 02                	jmp    0x645e89
  645e87:	33 f6                	xor    esi,esi
  645e89:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  645e8d:	89 75 00             	mov    DWORD PTR [ebp+0x0],esi
  645e90:	83 c5 04             	add    ebp,0x4
  645e93:	48                   	dec    eax
  645e94:	c7 44 24 20 ff ff ff 	mov    DWORD PTR [esp+0x20],0xffffffff
  645e9b:	ff 
  645e9c:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  645ea0:	0f 85 5a ff ff ff    	jne    0x645e00
  645ea6:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  645eaa:	5f                   	pop    edi
  645eab:	5e                   	pop    esi
  645eac:	5d                   	pop    ebp
  645ead:	5b                   	pop    ebx
  645eae:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  645eb5:	83 c4 14             	add    esp,0x14
  645eb8:	c3                   	ret
  645eb9:	cc                   	int3
  645eba:	cc                   	int3
  645ebb:	cc                   	int3
  645ebc:	cc                   	int3
  645ebd:	cc                   	int3
  645ebe:	cc                   	int3
  645ebf:	cc                   	int3
  645ec0:	56                   	push   esi
  645ec1:	8b f1                	mov    esi,ecx
  645ec3:	80 3e 00             	cmp    BYTE PTR [esi],0x0
  645ec6:	74 3a                	je     0x645f02
  645ec8:	e8 b3 e2 ff ff       	call   0x644180
  645ecd:	e8 de 6a 00 00       	call   0x64c9b0
  645ed2:	85 c0                	test   eax,eax
  645ed4:	75 0e                	jne    0x645ee4
  645ed6:	8b ce                	mov    ecx,esi
  645ed8:	e8 d3 1a fe ff       	call   0x6279b0
  645edd:	8b ce                	mov    ecx,esi
  645edf:	e8 dc f1 ff ff       	call   0x6450c0
  645ee4:	e8 c7 6a 00 00       	call   0x64c9b0
  645ee9:	85 c0                	test   eax,eax
  645eeb:	75 0e                	jne    0x645efb
  645eed:	6a 02                	push   0x2
  645eef:	6a 08                	push   0x8
  645ef1:	6a ff                	push   0xffffffff
  645ef3:	e8 08 a3 01 00       	call   0x660200
  645ef8:	83 c4 0c             	add    esp,0xc
  645efb:	c6 05 8a 03 92 00 00 	mov    BYTE PTR ds:0x92038a,0x0
  645f02:	5e                   	pop    esi
  645f03:	c3                   	ret
  645f04:	cc                   	int3
  645f05:	cc                   	int3
  645f06:	cc                   	int3
  645f07:	cc                   	int3
  645f08:	cc                   	int3
  645f09:	cc                   	int3
  645f0a:	cc                   	int3
  645f0b:	cc                   	int3
  645f0c:	cc                   	int3
  645f0d:	cc                   	int3
  645f0e:	cc                   	int3
  645f0f:	cc                   	int3
  645f10:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  645f16:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  645f1a:	6a ff                	push   0xffffffff
  645f1c:	68 58 9d 87 00       	push   0x879d58
  645f21:	50                   	push   eax
  645f22:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  645f29:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  645f2c:	83 ec 44             	sub    esp,0x44
  645f2f:	56                   	push   esi
  645f30:	be 49 92 24 09       	mov    esi,0x9249249
  645f35:	2b f0                	sub    esi,eax
  645f37:	3b f2                	cmp    esi,edx
  645f39:	5e                   	pop    esi
  645f3a:	73 51                	jae    0x645f8d
  645f3c:	6a 10                	push   0x10
  645f3e:	68 f8 28 89 00       	push   0x8928f8
  645f43:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  645f47:	c7 44 24 20 0f 00 00 	mov    DWORD PTR [esp+0x20],0xf
  645f4e:	00 
  645f4f:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  645f56:	00 
  645f57:	c6 44 24 0c 00       	mov    BYTE PTR [esp+0xc],0x0
  645f5c:	e8 4f a4 de ff       	call   0x4303b0
  645f61:	8d 04 24             	lea    eax,[esp]
  645f64:	50                   	push   eax
  645f65:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  645f69:	c7 44 24 50 00 00 00 	mov    DWORD PTR [esp+0x50],0x0
  645f70:	00 
  645f71:	e8 da cd de ff       	call   0x432d50
  645f76:	68 a8 9c 8c 00       	push   0x8c9ca8
  645f7b:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  645f7f:	51                   	push   ecx
  645f80:	c7 44 24 24 90 f2 8b 	mov    DWORD PTR [esp+0x24],0x8bf290
  645f87:	00 
  645f88:	e8 23 f7 17 00       	call   0x7c56b0
  645f8d:	03 c2                	add    eax,edx
  645f8f:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  645f92:	8b 4c 24 44          	mov    ecx,DWORD PTR [esp+0x44]
  645f96:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  645f9d:	83 c4 50             	add    esp,0x50
  645fa0:	c2 04 00             	ret    0x4
  645fa3:	cc                   	int3
  645fa4:	cc                   	int3
  645fa5:	cc                   	int3
  645fa6:	cc                   	int3
  645fa7:	cc                   	int3
  645fa8:	cc                   	int3
  645fa9:	cc                   	int3
  645faa:	cc                   	int3
  645fab:	cc                   	int3
  645fac:	cc                   	int3
  645fad:	cc                   	int3
  645fae:	cc                   	int3
  645faf:	cc                   	int3
  645fb0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  645fb6:	6a ff                	push   0xffffffff
  645fb8:	68 78 9d 87 00       	push   0x879d78
  645fbd:	50                   	push   eax
  645fbe:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  645fc2:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  645fc9:	83 ec 48             	sub    esp,0x48
  645fcc:	55                   	push   ebp
  645fcd:	8b e9                	mov    ebp,ecx
  645fcf:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  645fd2:	84 c9                	test   cl,cl
  645fd4:	56                   	push   esi
  645fd5:	74 4c                	je     0x646023
  645fd7:	6a 1b                	push   0x1b
  645fd9:	33 f6                	xor    esi,esi
  645fdb:	68 20 29 89 00       	push   0x892920
  645fe0:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  645fe4:	c7 44 24 2c 0f 00 00 	mov    DWORD PTR [esp+0x2c],0xf
  645feb:	00 
  645fec:	89 74 24 28          	mov    DWORD PTR [esp+0x28],esi
  645ff0:	c6 44 24 18 00       	mov    BYTE PTR [esp+0x18],0x0
  645ff5:	e8 b6 a3 de ff       	call   0x4303b0
  645ffa:	8d 44 24 0c          	lea    eax,[esp+0xc]
  645ffe:	50                   	push   eax
  645fff:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  646003:	89 74 24 5c          	mov    DWORD PTR [esp+0x5c],esi
  646007:	e8 44 cd de ff       	call   0x432d50
  64600c:	68 78 9f 8c 00       	push   0x8c9f78
  646011:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  646015:	51                   	push   ecx
  646016:	c7 44 24 30 c0 f2 8b 	mov    DWORD PTR [esp+0x30],0x8bf2c0
  64601d:	00 
  64601e:	e8 8d f6 17 00       	call   0x7c56b0
  646023:	53                   	push   ebx
  646024:	8b d8                	mov    ebx,eax
  646026:	57                   	push   edi
  646027:	8d 4c 24 6c          	lea    ecx,[esp+0x6c]
  64602b:	89 5c 24 10          	mov    DWORD PTR [esp+0x10],ebx
  64602f:	e8 5c 39 fe ff       	call   0x629990
  646034:	8b 03                	mov    eax,DWORD PTR [ebx]
  646036:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  646039:	84 c9                	test   cl,cl
  64603b:	74 05                	je     0x646042
  64603d:	8b 7b 08             	mov    edi,DWORD PTR [ebx+0x8]
  646040:	eb 19                	jmp    0x64605b
  646042:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  646045:	8a 4a 15             	mov    cl,BYTE PTR [edx+0x15]
  646048:	84 c9                	test   cl,cl
  64604a:	74 04                	je     0x646050
  64604c:	8b f8                	mov    edi,eax
  64604e:	eb 0b                	jmp    0x64605b
  646050:	8b 4c 24 6c          	mov    ecx,DWORD PTR [esp+0x6c]
  646054:	3b cb                	cmp    ecx,ebx
  646056:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  646059:	75 6e                	jne    0x6460c9
  64605b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  64605e:	84 c0                	test   al,al
  646060:	8b 73 04             	mov    esi,DWORD PTR [ebx+0x4]
  646063:	75 03                	jne    0x646068
  646065:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  646068:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  64606b:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  64606e:	75 05                	jne    0x646075
  646070:	89 78 04             	mov    DWORD PTR [eax+0x4],edi
  646073:	eb 0b                	jmp    0x646080
  646075:	39 1e                	cmp    DWORD PTR [esi],ebx
  646077:	75 04                	jne    0x64607d
  646079:	89 3e                	mov    DWORD PTR [esi],edi
  64607b:	eb 03                	jmp    0x646080
  64607d:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  646080:	8b 5d 04             	mov    ebx,DWORD PTR [ebp+0x4]
  646083:	8b 03                	mov    eax,DWORD PTR [ebx]
  646085:	3b 44 24 10          	cmp    eax,DWORD PTR [esp+0x10]
  646089:	75 16                	jne    0x6460a1
  64608b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  64608e:	84 c0                	test   al,al
  646090:	74 04                	je     0x646096
  646092:	8b c6                	mov    eax,esi
  646094:	eb 09                	jmp    0x64609f
  646096:	57                   	push   edi
  646097:	e8 e4 36 fe ff       	call   0x629780
  64609c:	83 c4 04             	add    esp,0x4
  64609f:	89 03                	mov    DWORD PTR [ebx],eax
  6460a1:	8b 5d 04             	mov    ebx,DWORD PTR [ebp+0x4]
  6460a4:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  6460a8:	39 4b 08             	cmp    DWORD PTR [ebx+0x8],ecx
  6460ab:	75 74                	jne    0x646121
  6460ad:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  6460b0:	84 c0                	test   al,al
  6460b2:	74 07                	je     0x6460bb
  6460b4:	8b c6                	mov    eax,esi
  6460b6:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  6460b9:	eb 66                	jmp    0x646121
  6460bb:	57                   	push   edi
  6460bc:	e8 9f 36 fe ff       	call   0x629760
  6460c1:	83 c4 04             	add    esp,0x4
  6460c4:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  6460c7:	eb 58                	jmp    0x646121
  6460c9:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  6460cc:	8b 13                	mov    edx,DWORD PTR [ebx]
  6460ce:	89 11                	mov    DWORD PTR [ecx],edx
  6460d0:	3b 4b 08             	cmp    ecx,DWORD PTR [ebx+0x8]
  6460d3:	75 04                	jne    0x6460d9
  6460d5:	8b f1                	mov    esi,ecx
  6460d7:	eb 1b                	jmp    0x6460f4
  6460d9:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  6460dc:	84 c0                	test   al,al
  6460de:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  6460e1:	75 03                	jne    0x6460e6
  6460e3:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  6460e6:	89 3e                	mov    DWORD PTR [esi],edi
  6460e8:	8b 43 08             	mov    eax,DWORD PTR [ebx+0x8]
  6460eb:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  6460ee:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  6460f1:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  6460f4:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  6460f7:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  6460fa:	75 05                	jne    0x646101
  6460fc:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  6460ff:	eb 0e                	jmp    0x64610f
  646101:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  646104:	39 18                	cmp    DWORD PTR [eax],ebx
  646106:	75 04                	jne    0x64610c
  646108:	89 08                	mov    DWORD PTR [eax],ecx
  64610a:	eb 03                	jmp    0x64610f
  64610c:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  64610f:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  646112:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  646115:	8a 53 14             	mov    dl,BYTE PTR [ebx+0x14]
  646118:	8a 41 14             	mov    al,BYTE PTR [ecx+0x14]
  64611b:	88 51 14             	mov    BYTE PTR [ecx+0x14],dl
  64611e:	88 43 14             	mov    BYTE PTR [ebx+0x14],al
  646121:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  646125:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  646128:	b3 01                	mov    bl,0x1
  64612a:	3a cb                	cmp    cl,bl
  64612c:	0f 85 ff 00 00 00    	jne    0x646231
  646132:	8b 4d 04             	mov    ecx,DWORD PTR [ebp+0x4]
  646135:	3b 79 04             	cmp    edi,DWORD PTR [ecx+0x4]
  646138:	0f 84 f0 00 00 00    	je     0x64622e
  64613e:	8b ff                	mov    edi,edi
  646140:	38 5f 14             	cmp    BYTE PTR [edi+0x14],bl
  646143:	0f 85 e5 00 00 00    	jne    0x64622e
  646149:	8b 06                	mov    eax,DWORD PTR [esi]
  64614b:	3b f8                	cmp    edi,eax
  64614d:	75 67                	jne    0x6461b6
  64614f:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646152:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  646155:	84 c9                	test   cl,cl
  646157:	75 12                	jne    0x64616b
  646159:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  64615c:	56                   	push   esi
  64615d:	8b cd                	mov    ecx,ebp
  64615f:	c6 46 14 00          	mov    BYTE PTR [esi+0x14],0x0
  646163:	e8 38 f3 fe ff       	call   0x6354a0
  646168:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  64616b:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  64616e:	84 c9                	test   cl,cl
  646170:	75 76                	jne    0x6461e8
  646172:	8b 10                	mov    edx,DWORD PTR [eax]
  646174:	38 5a 14             	cmp    BYTE PTR [edx+0x14],bl
  646177:	75 08                	jne    0x646181
  646179:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  64617c:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  64617f:	74 63                	je     0x6461e4
  646181:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  646184:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  646187:	75 14                	jne    0x64619d
  646189:	8b 10                	mov    edx,DWORD PTR [eax]
  64618b:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  64618e:	50                   	push   eax
  64618f:	8b cd                	mov    ecx,ebp
  646191:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  646195:	e8 26 36 fe ff       	call   0x6297c0
  64619a:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  64619d:	8a 4e 14             	mov    cl,BYTE PTR [esi+0x14]
  6461a0:	88 48 14             	mov    BYTE PTR [eax+0x14],cl
  6461a3:	88 5e 14             	mov    BYTE PTR [esi+0x14],bl
  6461a6:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  6461a9:	56                   	push   esi
  6461aa:	8b cd                	mov    ecx,ebp
  6461ac:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  6461af:	e8 ec f2 fe ff       	call   0x6354a0
  6461b4:	eb 78                	jmp    0x64622e
  6461b6:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  6461b9:	84 c9                	test   cl,cl
  6461bb:	75 11                	jne    0x6461ce
  6461bd:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  6461c0:	56                   	push   esi
  6461c1:	8b cd                	mov    ecx,ebp
  6461c3:	c6 46 14 00          	mov    BYTE PTR [esi+0x14],0x0
  6461c7:	e8 f4 35 fe ff       	call   0x6297c0
  6461cc:	8b 06                	mov    eax,DWORD PTR [esi]
  6461ce:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  6461d1:	84 c9                	test   cl,cl
  6461d3:	75 13                	jne    0x6461e8
  6461d5:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  6461d8:	38 5a 14             	cmp    BYTE PTR [edx+0x14],bl
  6461db:	75 20                	jne    0x6461fd
  6461dd:	8b 08                	mov    ecx,DWORD PTR [eax]
  6461df:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  6461e2:	75 19                	jne    0x6461fd
  6461e4:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  6461e8:	8b 55 04             	mov    edx,DWORD PTR [ebp+0x4]
  6461eb:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  6461ee:	8b fe                	mov    edi,esi
  6461f0:	3b f8                	cmp    edi,eax
  6461f2:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  6461f5:	0f 85 45 ff ff ff    	jne    0x646140
  6461fb:	eb 31                	jmp    0x64622e
  6461fd:	8b 08                	mov    ecx,DWORD PTR [eax]
  6461ff:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  646202:	75 14                	jne    0x646218
  646204:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  646207:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  64620a:	50                   	push   eax
  64620b:	8b cd                	mov    ecx,ebp
  64620d:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  646211:	e8 8a f2 fe ff       	call   0x6354a0
  646216:	8b 06                	mov    eax,DWORD PTR [esi]
  646218:	8a 4e 14             	mov    cl,BYTE PTR [esi+0x14]
  64621b:	88 48 14             	mov    BYTE PTR [eax+0x14],cl
  64621e:	88 5e 14             	mov    BYTE PTR [esi+0x14],bl
  646221:	8b 10                	mov    edx,DWORD PTR [eax]
  646223:	56                   	push   esi
  646224:	8b cd                	mov    ecx,ebp
  646226:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  646229:	e8 92 35 fe ff       	call   0x6297c0
  64622e:	88 5f 14             	mov    BYTE PTR [edi+0x14],bl
  646231:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  646235:	68 10 0f 89 00       	push   0x890f10
  64623a:	6a 18                	push   0x18
  64623c:	50                   	push   eax
  64623d:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646242:	e8 29 a1 f8 ff       	call   0x5d0370
  646247:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  64624a:	85 c0                	test   eax,eax
  64624c:	5f                   	pop    edi
  64624d:	5b                   	pop    ebx
  64624e:	76 04                	jbe    0x646254
  646250:	48                   	dec    eax
  646251:	89 45 08             	mov    DWORD PTR [ebp+0x8],eax
  646254:	8b 4c 24 64          	mov    ecx,DWORD PTR [esp+0x64]
  646258:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  64625c:	89 08                	mov    DWORD PTR [eax],ecx
  64625e:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  646262:	5e                   	pop    esi
  646263:	5d                   	pop    ebp
  646264:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  64626b:	83 c4 54             	add    esp,0x54
  64626e:	c2 08 00             	ret    0x8
  646271:	cc                   	int3
  646272:	cc                   	int3
  646273:	cc                   	int3
  646274:	cc                   	int3
  646275:	cc                   	int3
  646276:	cc                   	int3
  646277:	cc                   	int3
  646278:	cc                   	int3
  646279:	cc                   	int3
  64627a:	cc                   	int3
  64627b:	cc                   	int3
  64627c:	cc                   	int3
  64627d:	cc                   	int3
  64627e:	cc                   	int3
  64627f:	cc                   	int3
  646280:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  646286:	6a ff                	push   0xffffffff
  646288:	68 98 9d 87 00       	push   0x879d98
  64628d:	50                   	push   eax
  64628e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  646295:	83 ec 44             	sub    esp,0x44
  646298:	56                   	push   esi
  646299:	57                   	push   edi
  64629a:	8b f9                	mov    edi,ecx
  64629c:	81 7f 08 fe ff ff 1f 	cmp    DWORD PTR [edi+0x8],0x1ffffffe
  6462a3:	72 4c                	jb     0x6462f1
  6462a5:	6a 13                	push   0x13
  6462a7:	33 f6                	xor    esi,esi
  6462a9:	68 50 2b 89 00       	push   0x892b50
  6462ae:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  6462b2:	c7 44 24 28 0f 00 00 	mov    DWORD PTR [esp+0x28],0xf
  6462b9:	00 
  6462ba:	89 74 24 24          	mov    DWORD PTR [esp+0x24],esi
  6462be:	c6 44 24 14 00       	mov    BYTE PTR [esp+0x14],0x0
  6462c3:	e8 e8 a0 de ff       	call   0x4303b0
  6462c8:	8d 44 24 08          	lea    eax,[esp+0x8]
  6462cc:	50                   	push   eax
  6462cd:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  6462d1:	89 74 24 58          	mov    DWORD PTR [esp+0x58],esi
  6462d5:	e8 76 ca de ff       	call   0x432d50
  6462da:	68 a8 9c 8c 00       	push   0x8c9ca8
  6462df:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  6462e3:	51                   	push   ecx
  6462e4:	c7 44 24 2c 90 f2 8b 	mov    DWORD PTR [esp+0x2c],0x8bf290
  6462eb:	00 
  6462ec:	e8 bf f3 17 00       	call   0x7c56b0
  6462f1:	8b 54 24 68          	mov    edx,DWORD PTR [esp+0x68]
  6462f5:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  6462f8:	8b 74 24 64          	mov    esi,DWORD PTR [esp+0x64]
  6462fc:	53                   	push   ebx
  6462fd:	6a 00                	push   0x0
  6462ff:	52                   	push   edx
  646300:	50                   	push   eax
  646301:	56                   	push   esi
  646302:	50                   	push   eax
  646303:	8b cf                	mov    ecx,edi
  646305:	e8 c6 9b ff ff       	call   0x63fed0
  64630a:	8b 5f 08             	mov    ebx,DWORD PTR [edi+0x8]
  64630d:	8b c8                	mov    ecx,eax
  64630f:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646312:	43                   	inc    ebx
  646313:	3b f0                	cmp    esi,eax
  646315:	89 4c 24 6c          	mov    DWORD PTR [esp+0x6c],ecx
  646319:	89 5f 08             	mov    DWORD PTR [edi+0x8],ebx
  64631c:	75 10                	jne    0x64632e
  64631e:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  646321:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646324:	89 08                	mov    DWORD PTR [eax],ecx
  646326:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  646329:	89 4a 08             	mov    DWORD PTR [edx+0x8],ecx
  64632c:	eb 23                	jmp    0x646351
  64632e:	8a 44 24 64          	mov    al,BYTE PTR [esp+0x64]
  646332:	84 c0                	test   al,al
  646334:	74 0d                	je     0x646343
  646336:	89 0e                	mov    DWORD PTR [esi],ecx
  646338:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  64633b:	3b 30                	cmp    esi,DWORD PTR [eax]
  64633d:	75 12                	jne    0x646351
  64633f:	89 08                	mov    DWORD PTR [eax],ecx
  646341:	eb 0e                	jmp    0x646351
  646343:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  646346:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646349:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  64634c:	75 03                	jne    0x646351
  64634e:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  646351:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  646354:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  646358:	8d 41 04             	lea    eax,[ecx+0x4]
  64635b:	8b f1                	mov    esi,ecx
  64635d:	b3 01                	mov    bl,0x1
  64635f:	0f 85 a5 00 00 00    	jne    0x64640a
  646365:	55                   	push   ebp
  646366:	8b 08                	mov    ecx,DWORD PTR [eax]
  646368:	8b 69 04             	mov    ebp,DWORD PTR [ecx+0x4]
  64636b:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  64636e:	3b ca                	cmp    ecx,edx
  646370:	75 50                	jne    0x6463c2
  646372:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  646375:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  646379:	75 18                	jne    0x646393
  64637b:	8b 08                	mov    ecx,DWORD PTR [eax]
  64637d:	88 59 14             	mov    BYTE PTR [ecx+0x14],bl
  646380:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  646383:	8b 10                	mov    edx,DWORD PTR [eax]
  646385:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  646388:	c6 41 14 00          	mov    BYTE PTR [ecx+0x14],0x0
  64638c:	8b 10                	mov    edx,DWORD PTR [eax]
  64638e:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  646391:	eb 61                	jmp    0x6463f4
  646393:	3b 71 08             	cmp    esi,DWORD PTR [ecx+0x8]
  646396:	75 0a                	jne    0x6463a2
  646398:	8b f1                	mov    esi,ecx
  64639a:	56                   	push   esi
  64639b:	8b cf                	mov    ecx,edi
  64639d:	e8 fe f0 fe ff       	call   0x6354a0
  6463a2:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6463a5:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  6463a8:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  6463ab:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  6463ae:	c6 42 14 00          	mov    BYTE PTR [edx+0x14],0x0
  6463b2:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6463b5:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  6463b8:	51                   	push   ecx
  6463b9:	8b cf                	mov    ecx,edi
  6463bb:	e8 00 34 fe ff       	call   0x6297c0
  6463c0:	eb 32                	jmp    0x6463f4
  6463c2:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  6463c6:	74 b3                	je     0x64637b
  6463c8:	3b 31                	cmp    esi,DWORD PTR [ecx]
  6463ca:	75 0a                	jne    0x6463d6
  6463cc:	8b f1                	mov    esi,ecx
  6463ce:	56                   	push   esi
  6463cf:	8b cf                	mov    ecx,edi
  6463d1:	e8 ea 33 fe ff       	call   0x6297c0
  6463d6:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6463d9:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  6463dc:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  6463df:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  6463e2:	c6 42 14 00          	mov    BYTE PTR [edx+0x14],0x0
  6463e6:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6463e9:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  6463ec:	51                   	push   ecx
  6463ed:	8b cf                	mov    ecx,edi
  6463ef:	e8 ac f0 fe ff       	call   0x6354a0
  6463f4:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  6463f7:	8a 4a 14             	mov    cl,BYTE PTR [edx+0x14]
  6463fa:	84 c9                	test   cl,cl
  6463fc:	8d 46 04             	lea    eax,[esi+0x4]
  6463ff:	0f 84 61 ff ff ff    	je     0x646366
  646405:	8b 4c 24 70          	mov    ecx,DWORD PTR [esp+0x70]
  646409:	5d                   	pop    ebp
  64640a:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  64640d:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  646410:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  646414:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  646417:	5b                   	pop    ebx
  646418:	89 08                	mov    DWORD PTR [eax],ecx
  64641a:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  64641e:	5f                   	pop    edi
  64641f:	5e                   	pop    esi
  646420:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  646427:	83 c4 50             	add    esp,0x50
  64642a:	c2 10 00             	ret    0x10
  64642d:	cc                   	int3
  64642e:	cc                   	int3
  64642f:	cc                   	int3
  646430:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  646436:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  64643a:	6a ff                	push   0xffffffff
  64643c:	68 b8 9d 87 00       	push   0x879db8
  646441:	50                   	push   eax
  646442:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  646449:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  64644c:	83 ec 44             	sub    esp,0x44
  64644f:	56                   	push   esi
  646450:	be cc cc cc 0c       	mov    esi,0xccccccc
  646455:	2b f0                	sub    esi,eax
  646457:	3b f2                	cmp    esi,edx
  646459:	5e                   	pop    esi
  64645a:	73 51                	jae    0x6464ad
  64645c:	6a 10                	push   0x10
  64645e:	68 f8 28 89 00       	push   0x8928f8
  646463:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  646467:	c7 44 24 20 0f 00 00 	mov    DWORD PTR [esp+0x20],0xf
  64646e:	00 
  64646f:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  646476:	00 
  646477:	c6 44 24 0c 00       	mov    BYTE PTR [esp+0xc],0x0
  64647c:	e8 2f 9f de ff       	call   0x4303b0
  646481:	8d 04 24             	lea    eax,[esp]
  646484:	50                   	push   eax
  646485:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  646489:	c7 44 24 50 00 00 00 	mov    DWORD PTR [esp+0x50],0x0
  646490:	00 
  646491:	e8 ba c8 de ff       	call   0x432d50
  646496:	68 a8 9c 8c 00       	push   0x8c9ca8
  64649b:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  64649f:	51                   	push   ecx
  6464a0:	c7 44 24 24 90 f2 8b 	mov    DWORD PTR [esp+0x24],0x8bf290
  6464a7:	00 
  6464a8:	e8 03 f2 17 00       	call   0x7c56b0
  6464ad:	03 c2                	add    eax,edx
  6464af:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  6464b2:	8b 4c 24 44          	mov    ecx,DWORD PTR [esp+0x44]
  6464b6:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6464bd:	83 c4 50             	add    esp,0x50
  6464c0:	c2 04 00             	ret    0x4
  6464c3:	cc                   	int3
  6464c4:	cc                   	int3
  6464c5:	cc                   	int3
  6464c6:	cc                   	int3
  6464c7:	cc                   	int3
  6464c8:	cc                   	int3
  6464c9:	cc                   	int3
  6464ca:	cc                   	int3
  6464cb:	cc                   	int3
  6464cc:	cc                   	int3
  6464cd:	cc                   	int3
  6464ce:	cc                   	int3
  6464cf:	cc                   	int3
  6464d0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6464d6:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  6464da:	6a ff                	push   0xffffffff
  6464dc:	68 d8 9d 87 00       	push   0x879dd8
  6464e1:	50                   	push   eax
  6464e2:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6464e9:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  6464ec:	83 ec 44             	sub    esp,0x44
  6464ef:	56                   	push   esi
  6464f0:	be ff ff ff 3f       	mov    esi,0x3fffffff
  6464f5:	2b f0                	sub    esi,eax
  6464f7:	3b f2                	cmp    esi,edx
  6464f9:	5e                   	pop    esi
  6464fa:	73 51                	jae    0x64654d
  6464fc:	6a 10                	push   0x10
  6464fe:	68 f8 28 89 00       	push   0x8928f8
  646503:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  646507:	c7 44 24 20 0f 00 00 	mov    DWORD PTR [esp+0x20],0xf
  64650e:	00 
  64650f:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  646516:	00 
  646517:	c6 44 24 0c 00       	mov    BYTE PTR [esp+0xc],0x0
  64651c:	e8 8f 9e de ff       	call   0x4303b0
  646521:	8d 04 24             	lea    eax,[esp]
  646524:	50                   	push   eax
  646525:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  646529:	c7 44 24 50 00 00 00 	mov    DWORD PTR [esp+0x50],0x0
  646530:	00 
  646531:	e8 1a c8 de ff       	call   0x432d50
  646536:	68 a8 9c 8c 00       	push   0x8c9ca8
  64653b:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  64653f:	51                   	push   ecx
  646540:	c7 44 24 24 90 f2 8b 	mov    DWORD PTR [esp+0x24],0x8bf290
  646547:	00 
  646548:	e8 63 f1 17 00       	call   0x7c56b0
  64654d:	03 c2                	add    eax,edx
  64654f:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  646552:	8b 4c 24 44          	mov    ecx,DWORD PTR [esp+0x44]
  646556:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  64655d:	83 c4 50             	add    esp,0x50
  646560:	c2 04 00             	ret    0x4
  646563:	cc                   	int3
  646564:	cc                   	int3
  646565:	cc                   	int3
  646566:	cc                   	int3
  646567:	cc                   	int3
  646568:	cc                   	int3
  646569:	cc                   	int3
  64656a:	cc                   	int3
  64656b:	cc                   	int3
  64656c:	cc                   	int3
  64656d:	cc                   	int3
  64656e:	cc                   	int3
  64656f:	cc                   	int3
  646570:	6a ff                	push   0xffffffff
  646572:	68 f8 9d 87 00       	push   0x879df8
  646577:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  64657d:	50                   	push   eax
  64657e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  646585:	83 ec 08             	sub    esp,0x8
  646588:	56                   	push   esi
  646589:	8b f1                	mov    esi,ecx
  64658b:	89 74 24 08          	mov    DWORD PTR [esp+0x8],esi
  64658f:	c7 06 04 72 8a 00    	mov    DWORD PTR [esi],0x8a7204
  646595:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  646598:	85 c0                	test   eax,eax
  64659a:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  6465a1:	00 
  6465a2:	0f 84 eb 00 00 00    	je     0x646693
  6465a8:	8b 0d b4 0e 92 00    	mov    ecx,DWORD PTR ds:0x920eb4
  6465ae:	50                   	push   eax
  6465af:	a1 ac 0e 92 00       	mov    eax,ds:0x920eac
  6465b4:	8d 14 c8             	lea    edx,[eax+ecx*8]
  6465b7:	52                   	push   edx
  6465b8:	50                   	push   eax
  6465b9:	e8 32 ec f8 ff       	call   0x5d51f0
  6465be:	83 c4 0c             	add    esp,0xc
  6465c1:	85 c0                	test   eax,eax
  6465c3:	0f 84 ca 00 00 00    	je     0x646693
  6465c9:	53                   	push   ebx
  6465ca:	8b 58 04             	mov    ebx,DWORD PTR [eax+0x4]
  6465cd:	85 db                	test   ebx,ebx
  6465cf:	0f 84 bd 00 00 00    	je     0x646692
  6465d5:	55                   	push   ebp
  6465d6:	8b 6e 08             	mov    ebp,DWORD PTR [esi+0x8]
  6465d9:	68 28 7f 8a 00       	push   0x8a7f28
  6465de:	e8 5d 5c f8 ff       	call   0x5cc240
  6465e3:	83 c4 04             	add    esp,0x4
  6465e6:	3b e8                	cmp    ebp,eax
  6465e8:	75 03                	jne    0x6465ed
  6465ea:	8b 6e 18             	mov    ebp,DWORD PTR [esi+0x18]
  6465ed:	8b 46 10             	mov    eax,DWORD PTR [esi+0x10]
  6465f0:	3d bc c6 9e 66       	cmp    eax,0x669ec6bc
  6465f5:	57                   	push   edi
  6465f6:	bf 02 00 00 00       	mov    edi,0x2
  6465fb:	77 29                	ja     0x646626
  6465fd:	74 20                	je     0x64661f
  6465ff:	85 c0                	test   eax,eax
  646601:	74 15                	je     0x646618
  646603:	3d 91 bf 2a 10       	cmp    eax,0x102abf91
  646608:	74 0e                	je     0x646618
  64660a:	3d 1d 74 56 3c       	cmp    eax,0x3c56741d
  64660f:	75 23                	jne    0x646634
  646611:	bf 03 00 00 00       	mov    edi,0x3
  646616:	eb 2c                	jmp    0x646644
  646618:	bf 02 00 00 00       	mov    edi,0x2
  64661d:	eb 25                	jmp    0x646644
  64661f:	bf 01 00 00 00       	mov    edi,0x1
  646624:	eb 1e                	jmp    0x646644
  646626:	3d 2e 46 6f 93       	cmp    eax,0x936f462e
  64662b:	74 12                	je     0x64663f
  64662d:	3d 0a 66 7f cc       	cmp    eax,0xcc7f660a
  646632:	74 07                	je     0x64663b
  646634:	e8 e7 66 e1 ff       	call   0x45cd20
  646639:	eb 09                	jmp    0x646644
  64663b:	33 ff                	xor    edi,edi
  64663d:	eb 05                	jmp    0x646644
  64663f:	bf 04 00 00 00       	mov    edi,0x4
  646644:	3b 2d bc dd 91 00    	cmp    ebp,DWORD PTR ds:0x91ddbc
  64664a:	8b 03                	mov    eax,DWORD PTR [ebx]
  64664c:	74 25                	je     0x646673
  64664e:	55                   	push   ebp
  64664f:	8b cb                	mov    ecx,ebx
  646651:	ff 50 28             	call   DWORD PTR [eax+0x28]
  646654:	8b d8                	mov    ebx,eax
  646656:	85 db                	test   ebx,ebx
  646658:	74 36                	je     0x646690
  64665a:	8b 6e 0c             	mov    ebp,DWORD PTR [esi+0xc]
  64665d:	57                   	push   edi
  64665e:	6a 00                	push   0x0
  646660:	e8 7b 27 0a 00       	call   0x6e8de0
  646665:	51                   	push   ecx
  646666:	d9 1c 24             	fstp   DWORD PTR [esp]
  646669:	55                   	push   ebp
  64666a:	8b cb                	mov    ecx,ebx
  64666c:	e8 cf f3 ff ff       	call   0x645a40
  646671:	eb 1d                	jmp    0x646690
  646673:	8b 6e 0c             	mov    ebp,DWORD PTR [esi+0xc]
  646676:	57                   	push   edi
  646677:	6a 00                	push   0x0
  646679:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  64667d:	e8 5e 27 0a 00       	call   0x6e8de0
  646682:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  646686:	51                   	push   ecx
  646687:	d9 1c 24             	fstp   DWORD PTR [esp]
  64668a:	55                   	push   ebp
  64668b:	8b cb                	mov    ecx,ebx
  64668d:	ff 50 34             	call   DWORD PTR [eax+0x34]
  646690:	5f                   	pop    edi
  646691:	5d                   	pop    ebp
  646692:	5b                   	pop    ebx
  646693:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  646697:	c7 06 f8 66 8a 00    	mov    DWORD PTR [esi],0x8a66f8
  64669d:	5e                   	pop    esi
  64669e:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6466a5:	83 c4 14             	add    esp,0x14
  6466a8:	c3                   	ret
  6466a9:	cc                   	int3
  6466aa:	cc                   	int3
  6466ab:	cc                   	int3
  6466ac:	cc                   	int3
  6466ad:	cc                   	int3
  6466ae:	cc                   	int3
  6466af:	cc                   	int3
  6466b0:	6a ff                	push   0xffffffff
  6466b2:	68 18 9e 87 00       	push   0x879e18
  6466b7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6466bd:	50                   	push   eax
  6466be:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6466c5:	51                   	push   ecx
  6466c6:	53                   	push   ebx
  6466c7:	8b d9                	mov    ebx,ecx
  6466c9:	56                   	push   esi
  6466ca:	89 5c 24 08          	mov    DWORD PTR [esp+0x8],ebx
  6466ce:	8b b3 70 02 00 00    	mov    esi,DWORD PTR [ebx+0x270]
  6466d4:	85 f6                	test   esi,esi
  6466d6:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  6466dd:	00 
  6466de:	74 33                	je     0x646713
  6466e0:	8b ce                	mov    ecx,esi
  6466e2:	e8 29 eb fe ff       	call   0x635210
  6466e7:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  6466ea:	85 c0                	test   eax,eax
  6466ec:	74 0f                	je     0x6466fd
  6466ee:	6a 00                	push   0x0
  6466f0:	6a 24                	push   0x24
  6466f2:	50                   	push   eax
  6466f3:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6466f8:	e8 73 9c f8 ff       	call   0x5d0370
  6466fd:	6a 00                	push   0x0
  6466ff:	6a 0c                	push   0xc
  646701:	56                   	push   esi
  646702:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646707:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  64670e:	e8 5d 9c f8 ff       	call   0x5d0370
  646713:	8b cb                	mov    ecx,ebx
  646715:	e8 b6 98 ff ff       	call   0x63ffd0
  64671a:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  64671e:	5e                   	pop    esi
  64671f:	5b                   	pop    ebx
  646720:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  646727:	83 c4 10             	add    esp,0x10
  64672a:	c3                   	ret
  64672b:	cc                   	int3
  64672c:	cc                   	int3
  64672d:	cc                   	int3
  64672e:	cc                   	int3
  64672f:	cc                   	int3
  646730:	53                   	push   ebx
  646731:	57                   	push   edi
  646732:	8b f9                	mov    edi,ecx
  646734:	8b 47 1c             	mov    eax,DWORD PTR [edi+0x1c]
  646737:	33 db                	xor    ebx,ebx
  646739:	3b c3                	cmp    eax,ebx
  64673b:	74 6e                	je     0x6467ab
  64673d:	8b 47 28             	mov    eax,DWORD PTR [edi+0x28]
  646740:	55                   	push   ebp
  646741:	33 ed                	xor    ebp,ebp
  646743:	3b c3                	cmp    eax,ebx
  646745:	89 5f 1c             	mov    DWORD PTR [edi+0x1c],ebx
  646748:	76 60                	jbe    0x6467aa
  64674a:	56                   	push   esi
  64674b:	eb 03                	jmp    0x646750
  64674d:	8d 49 00             	lea    ecx,[ecx+0x0]
  646750:	8b 77 24             	mov    esi,DWORD PTR [edi+0x24]
  646753:	8b 04 1e             	mov    eax,DWORD PTR [esi+ebx*1]
  646756:	03 f3                	add    esi,ebx
  646758:	85 c0                	test   eax,eax
  64675a:	74 42                	je     0x64679e
  64675c:	8b 0d a4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203a4
  646762:	33 c0                	xor    eax,eax
  646764:	85 c9                	test   ecx,ecx
  646766:	76 16                	jbe    0x64677e
  646768:	eb 06                	jmp    0x646770
  64676a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  646770:	39 34 85 48 e1 91 00 	cmp    DWORD PTR [eax*4+0x91e148],esi
  646777:	74 08                	je     0x646781
  646779:	40                   	inc    eax
  64677a:	3b c1                	cmp    eax,ecx
  64677c:	72 f2                	jb     0x646770
  64677e:	83 c8 ff             	or     eax,0xffffffff
  646781:	8b 4e 18             	mov    ecx,DWORD PTR [esi+0x18]
  646784:	8b 15 28 04 92 00    	mov    edx,DWORD PTR ds:0x920428
  64678a:	6a 00                	push   0x0
  64678c:	6a 01                	push   0x1
  64678e:	51                   	push   ecx
  64678f:	50                   	push   eax
  646790:	52                   	push   edx
  646791:	8b ce                	mov    ecx,esi
  646793:	e8 28 f4 ff ff       	call   0x645bc0
  646798:	c7 06 00 00 00 00    	mov    DWORD PTR [esi],0x0
  64679e:	8b 47 28             	mov    eax,DWORD PTR [edi+0x28]
  6467a1:	45                   	inc    ebp
  6467a2:	83 c3 40             	add    ebx,0x40
  6467a5:	3b e8                	cmp    ebp,eax
  6467a7:	72 a7                	jb     0x646750
  6467a9:	5e                   	pop    esi
  6467aa:	5d                   	pop    ebp
  6467ab:	5f                   	pop    edi
  6467ac:	5b                   	pop    ebx
  6467ad:	c3                   	ret
  6467ae:	cc                   	int3
  6467af:	cc                   	int3
  6467b0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  6467b4:	8b 01                	mov    eax,DWORD PTR [ecx]
  6467b6:	52                   	push   edx
  6467b7:	ff 50 28             	call   DWORD PTR [eax+0x28]
  6467ba:	85 c0                	test   eax,eax
  6467bc:	74 1e                	je     0x6467dc
  6467be:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  6467c2:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6467c6:	51                   	push   ecx
  6467c7:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  6467cb:	52                   	push   edx
  6467cc:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6467d0:	51                   	push   ecx
  6467d1:	52                   	push   edx
  6467d2:	8b c8                	mov    ecx,eax
  6467d4:	e8 67 f2 ff ff       	call   0x645a40
  6467d9:	c2 14 00             	ret    0x14
  6467dc:	32 c0                	xor    al,al
  6467de:	c2 14 00             	ret    0x14
  6467e1:	cc                   	int3
  6467e2:	cc                   	int3
  6467e3:	cc                   	int3
  6467e4:	cc                   	int3
  6467e5:	cc                   	int3
  6467e6:	cc                   	int3
  6467e7:	cc                   	int3
  6467e8:	cc                   	int3
  6467e9:	cc                   	int3
  6467ea:	cc                   	int3
  6467eb:	cc                   	int3
  6467ec:	cc                   	int3
  6467ed:	cc                   	int3
  6467ee:	cc                   	int3
  6467ef:	cc                   	int3
  6467f0:	51                   	push   ecx
  6467f1:	55                   	push   ebp
  6467f2:	56                   	push   esi
  6467f3:	8b f1                	mov    esi,ecx
  6467f5:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  6467f8:	32 c0                	xor    al,al
  6467fa:	33 ed                	xor    ebp,ebp
  6467fc:	85 c9                	test   ecx,ecx
  6467fe:	88 44 24 0b          	mov    BYTE PTR [esp+0xb],al
  646802:	76 40                	jbe    0x646844
  646804:	53                   	push   ebx
  646805:	8b 5c 24 20          	mov    ebx,DWORD PTR [esp+0x20]
  646809:	57                   	push   edi
  64680a:	33 ff                	xor    edi,edi
  64680c:	8d 64 24 00          	lea    esp,[esp+0x0]
  646810:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  646814:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  646818:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  64681c:	53                   	push   ebx
  64681d:	50                   	push   eax
  64681e:	51                   	push   ecx
  64681f:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  646822:	52                   	push   edx
  646823:	03 cf                	add    ecx,edi
  646825:	e8 16 f2 ff ff       	call   0x645a40
  64682a:	84 c0                	test   al,al
  64682c:	74 05                	je     0x646833
  64682e:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  646833:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  646836:	45                   	inc    ebp
  646837:	83 c7 40             	add    edi,0x40
  64683a:	3b e8                	cmp    ebp,eax
  64683c:	72 d2                	jb     0x646810
  64683e:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  646842:	5f                   	pop    edi
  646843:	5b                   	pop    ebx
  646844:	5e                   	pop    esi
  646845:	5d                   	pop    ebp
  646846:	59                   	pop    ecx
  646847:	c2 10 00             	ret    0x10
  64684a:	cc                   	int3
  64684b:	cc                   	int3
  64684c:	cc                   	int3
  64684d:	cc                   	int3
  64684e:	cc                   	int3
  64684f:	cc                   	int3
  646850:	51                   	push   ecx
  646851:	55                   	push   ebp
  646852:	56                   	push   esi
  646853:	8b f1                	mov    esi,ecx
  646855:	8b 4e 28             	mov    ecx,DWORD PTR [esi+0x28]
  646858:	32 c0                	xor    al,al
  64685a:	33 ed                	xor    ebp,ebp
  64685c:	85 c9                	test   ecx,ecx
  64685e:	88 44 24 0b          	mov    BYTE PTR [esp+0xb],al
  646862:	76 42                	jbe    0x6468a6
  646864:	53                   	push   ebx
  646865:	8b 5c 24 1c          	mov    ebx,DWORD PTR [esp+0x1c]
  646869:	57                   	push   edi
  64686a:	33 ff                	xor    edi,edi
  64686c:	8d 64 24 00          	lea    esp,[esp+0x0]
  646870:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  646874:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  646878:	8b 15 58 04 92 00    	mov    edx,DWORD PTR ds:0x920458
  64687e:	53                   	push   ebx
  64687f:	50                   	push   eax
  646880:	51                   	push   ecx
  646881:	8b 4e 24             	mov    ecx,DWORD PTR [esi+0x24]
  646884:	52                   	push   edx
  646885:	03 cf                	add    ecx,edi
  646887:	e8 b4 f1 ff ff       	call   0x645a40
  64688c:	84 c0                	test   al,al
  64688e:	74 05                	je     0x646895
  646890:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  646895:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  646898:	45                   	inc    ebp
  646899:	83 c7 40             	add    edi,0x40
  64689c:	3b e8                	cmp    ebp,eax
  64689e:	72 d0                	jb     0x646870
  6468a0:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  6468a4:	5f                   	pop    edi
  6468a5:	5b                   	pop    ebx
  6468a6:	5e                   	pop    esi
  6468a7:	5d                   	pop    ebp
  6468a8:	59                   	pop    ecx
  6468a9:	c2 0c 00             	ret    0xc
  6468ac:	cc                   	int3
  6468ad:	cc                   	int3
  6468ae:	cc                   	int3
  6468af:	cc                   	int3
  6468b0:	56                   	push   esi
  6468b1:	8b f1                	mov    esi,ecx
  6468b3:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  6468b6:	85 c0                	test   eax,eax
  6468b8:	74 0f                	je     0x6468c9
  6468ba:	8b 40 0c             	mov    eax,DWORD PTR [eax+0xc]
  6468bd:	8b 4e 18             	mov    ecx,DWORD PTR [esi+0x18]
  6468c0:	50                   	push   eax
  6468c1:	51                   	push   ecx
  6468c2:	8b ce                	mov    ecx,esi
  6468c4:	e8 87 da ff ff       	call   0x644350
  6468c9:	8b 0d a4 03 92 00    	mov    ecx,DWORD PTR ds:0x9203a4
  6468cf:	33 c0                	xor    eax,eax
  6468d1:	85 c9                	test   ecx,ecx
  6468d3:	76 0e                	jbe    0x6468e3
  6468d5:	39 34 85 48 e1 91 00 	cmp    DWORD PTR [eax*4+0x91e148],esi
  6468dc:	74 08                	je     0x6468e6
  6468de:	40                   	inc    eax
  6468df:	3b c1                	cmp    eax,ecx
  6468e1:	72 f2                	jb     0x6468d5
  6468e3:	83 c8 ff             	or     eax,0xffffffff
  6468e6:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6468ea:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  6468ee:	52                   	push   edx
  6468ef:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  6468f3:	51                   	push   ecx
  6468f4:	52                   	push   edx
  6468f5:	50                   	push   eax
  6468f6:	a1 14 04 92 00       	mov    eax,ds:0x920414
  6468fb:	50                   	push   eax
  6468fc:	8b ce                	mov    ecx,esi
  6468fe:	e8 bd f2 ff ff       	call   0x645bc0
  646903:	5e                   	pop    esi
  646904:	c2 0c 00             	ret    0xc
  646907:	cc                   	int3
  646908:	cc                   	int3
  646909:	cc                   	int3
  64690a:	cc                   	int3
  64690b:	cc                   	int3
  64690c:	cc                   	int3
  64690d:	cc                   	int3
  64690e:	cc                   	int3
  64690f:	cc                   	int3
  646910:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  646914:	56                   	push   esi
  646915:	57                   	push   edi
  646916:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  64691a:	50                   	push   eax
  64691b:	57                   	push   edi
  64691c:	8b f1                	mov    esi,ecx
  64691e:	e8 5d db ff ff       	call   0x644480
  646923:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  646927:	8b 15 60 04 92 00    	mov    edx,DWORD PTR ds:0x920460
  64692d:	6a 02                	push   0x2
  64692f:	51                   	push   ecx
  646930:	57                   	push   edi
  646931:	52                   	push   edx
  646932:	8b ce                	mov    ecx,esi
  646934:	e8 07 f1 ff ff       	call   0x645a40
  646939:	5f                   	pop    edi
  64693a:	5e                   	pop    esi
  64693b:	c2 0c 00             	ret    0xc
  64693e:	cc                   	int3
  64693f:	cc                   	int3
  646940:	57                   	push   edi
  646941:	8b f9                	mov    edi,ecx
  646943:	8b 0f                	mov    ecx,DWORD PTR [edi]
  646945:	85 c9                	test   ecx,ecx
  646947:	74 06                	je     0x64694f
  646949:	8b 01                	mov    eax,DWORD PTR [ecx]
  64694b:	6a 01                	push   0x1
  64694d:	ff 10                	call   DWORD PTR [eax]
  64694f:	8b 4f 10             	mov    ecx,DWORD PTR [edi+0x10]
  646952:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  646955:	56                   	push   esi
  646956:	8b 30                	mov    esi,DWORD PTR [eax]
  646958:	3b f0                	cmp    esi,eax
  64695a:	74 1d                	je     0x646979
  64695c:	8d 64 24 00          	lea    esp,[esp+0x0]
  646960:	8b c6                	mov    eax,esi
  646962:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  646965:	85 c9                	test   ecx,ecx
  646967:	8b 36                	mov    esi,DWORD PTR [esi]
  646969:	74 06                	je     0x646971
  64696b:	8b 11                	mov    edx,DWORD PTR [ecx]
  64696d:	6a 01                	push   0x1
  64696f:	ff 12                	call   DWORD PTR [edx]
  646971:	8b 47 10             	mov    eax,DWORD PTR [edi+0x10]
  646974:	3b 70 04             	cmp    esi,DWORD PTR [eax+0x4]
  646977:	75 e7                	jne    0x646960
  646979:	8b 7f 10             	mov    edi,DWORD PTR [edi+0x10]
  64697c:	85 ff                	test   edi,edi
  64697e:	5e                   	pop    esi
  64697f:	74 16                	je     0x646997
  646981:	8b cf                	mov    ecx,edi
  646983:	e8 08 e4 ff ff       	call   0x644d90
  646988:	6a 00                	push   0x0
  64698a:	6a 0c                	push   0xc
  64698c:	57                   	push   edi
  64698d:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646992:	e8 d9 99 f8 ff       	call   0x5d0370
  646997:	5f                   	pop    edi
  646998:	c3                   	ret
  646999:	cc                   	int3
  64699a:	cc                   	int3
  64699b:	cc                   	int3
  64699c:	cc                   	int3
  64699d:	cc                   	int3
  64699e:	cc                   	int3
  64699f:	cc                   	int3
  6469a0:	56                   	push   esi
  6469a1:	8b f1                	mov    esi,ecx
  6469a3:	e8 98 ff ff ff       	call   0x646940
  6469a8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  6469ad:	74 09                	je     0x6469b8
  6469af:	56                   	push   esi
  6469b0:	e8 4b c1 00 00       	call   0x652b00
  6469b5:	83 c4 04             	add    esp,0x4
  6469b8:	8b c6                	mov    eax,esi
  6469ba:	5e                   	pop    esi
  6469bb:	c2 04 00             	ret    0x4
  6469be:	cc                   	int3
  6469bf:	cc                   	int3
  6469c0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6469c6:	6a ff                	push   0xffffffff
  6469c8:	68 3f 9e 87 00       	push   0x879e3f
  6469cd:	50                   	push   eax
  6469ce:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6469d2:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6469d9:	53                   	push   ebx
  6469da:	55                   	push   ebp
  6469db:	56                   	push   esi
  6469dc:	8b f1                	mov    esi,ecx
  6469de:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  6469e1:	33 c0                	xor    eax,eax
  6469e3:	c7 06 30 7f 8a 00    	mov    DWORD PTR [esi],0x8a7f30
  6469e9:	c7 46 28 e8 03 00 00 	mov    DWORD PTR [esi+0x28],0x3e8
  6469f0:	8d 6e 08             	lea    ebp,[esi+0x8]
  6469f3:	89 45 00             	mov    DWORD PTR [ebp+0x0],eax
  6469f6:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  6469f9:	89 46 10             	mov    DWORD PTR [esi+0x10],eax
  6469fc:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  6469ff:	89 46 18             	mov    DWORD PTR [esi+0x18],eax
  646a02:	89 46 1c             	mov    DWORD PTR [esi+0x1c],eax
  646a05:	89 46 20             	mov    DWORD PTR [esi+0x20],eax
  646a08:	89 46 24             	mov    DWORD PTR [esi+0x24],eax
  646a0b:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  646a0e:	33 db                	xor    ebx,ebx
  646a10:	3b c8                	cmp    ecx,eax
  646a12:	57                   	push   edi
  646a13:	7e 55                	jle    0x646a6a
  646a15:	eb 09                	jmp    0x646a20
  646a17:	33 c0                	xor    eax,eax
  646a19:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  646a20:	50                   	push   eax
  646a21:	6a 0c                	push   0xc
  646a23:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646a28:	e8 a3 bf f8 ff       	call   0x5d29d0
  646a2d:	8b f8                	mov    edi,eax
  646a2f:	89 7c 24 20          	mov    DWORD PTR [esp+0x20],edi
  646a33:	85 ff                	test   edi,edi
  646a35:	c7 44 24 18 00 00 00 	mov    DWORD PTR [esp+0x18],0x0
  646a3c:	00 
  646a3d:	74 13                	je     0x646a52
  646a3f:	8b cf                	mov    ecx,edi
  646a41:	e8 0a e7 fe ff       	call   0x635150
  646a46:	89 47 04             	mov    DWORD PTR [edi+0x4],eax
  646a49:	c7 47 08 00 00 00 00 	mov    DWORD PTR [edi+0x8],0x0
  646a50:	eb 02                	jmp    0x646a54
  646a52:	33 ff                	xor    edi,edi
  646a54:	89 7d 00             	mov    DWORD PTR [ebp+0x0],edi
  646a57:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  646a5a:	43                   	inc    ebx
  646a5b:	83 c5 04             	add    ebp,0x4
  646a5e:	3b d8                	cmp    ebx,eax
  646a60:	c7 44 24 18 ff ff ff 	mov    DWORD PTR [esp+0x18],0xffffffff
  646a67:	ff 
  646a68:	7c ad                	jl     0x646a17
  646a6a:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  646a6e:	5f                   	pop    edi
  646a6f:	8b c6                	mov    eax,esi
  646a71:	5e                   	pop    esi
  646a72:	5d                   	pop    ebp
  646a73:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  646a7a:	5b                   	pop    ebx
  646a7b:	83 c4 0c             	add    esp,0xc
  646a7e:	c2 04 00             	ret    0x4
  646a81:	cc                   	int3
  646a82:	cc                   	int3
  646a83:	cc                   	int3
  646a84:	cc                   	int3
  646a85:	cc                   	int3
  646a86:	cc                   	int3
  646a87:	cc                   	int3
  646a88:	cc                   	int3
  646a89:	cc                   	int3
  646a8a:	cc                   	int3
  646a8b:	cc                   	int3
  646a8c:	cc                   	int3
  646a8d:	cc                   	int3
  646a8e:	cc                   	int3
  646a8f:	cc                   	int3
  646a90:	53                   	push   ebx
  646a91:	8b d9                	mov    ebx,ecx
  646a93:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  646a96:	55                   	push   ebp
  646a97:	33 ed                	xor    ebp,ebp
  646a99:	85 c0                	test   eax,eax
  646a9b:	c7 03 30 7f 8a 00    	mov    DWORD PTR [ebx],0x8a7f30
  646aa1:	7e 2e                	jle    0x646ad1
  646aa3:	56                   	push   esi
  646aa4:	57                   	push   edi
  646aa5:	8d 7b 08             	lea    edi,[ebx+0x8]
  646aa8:	8b 37                	mov    esi,DWORD PTR [edi]
  646aaa:	85 f6                	test   esi,esi
  646aac:	74 16                	je     0x646ac4
  646aae:	8b ce                	mov    ecx,esi
  646ab0:	e8 5b e3 ff ff       	call   0x644e10
  646ab5:	6a 00                	push   0x0
  646ab7:	6a 0c                	push   0xc
  646ab9:	56                   	push   esi
  646aba:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646abf:	e8 ac 98 f8 ff       	call   0x5d0370
  646ac4:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  646ac7:	45                   	inc    ebp
  646ac8:	83 c7 04             	add    edi,0x4
  646acb:	3b e8                	cmp    ebp,eax
  646acd:	7c d9                	jl     0x646aa8
  646acf:	5f                   	pop    edi
  646ad0:	5e                   	pop    esi
  646ad1:	5d                   	pop    ebp
  646ad2:	5b                   	pop    ebx
  646ad3:	c3                   	ret
  646ad4:	cc                   	int3
  646ad5:	cc                   	int3
  646ad6:	cc                   	int3
  646ad7:	cc                   	int3
  646ad8:	cc                   	int3
  646ad9:	cc                   	int3
  646ada:	cc                   	int3
  646adb:	cc                   	int3
  646adc:	cc                   	int3
  646add:	cc                   	int3
  646ade:	cc                   	int3
  646adf:	cc                   	int3
  646ae0:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  646ae4:	53                   	push   ebx
  646ae5:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  646ae9:	56                   	push   esi
  646aea:	57                   	push   edi
  646aeb:	8b f9                	mov    edi,ecx
  646aed:	8b 4b 04             	mov    ecx,DWORD PTR [ebx+0x4]
  646af0:	50                   	push   eax
  646af1:	51                   	push   ecx
  646af2:	53                   	push   ebx
  646af3:	8b cf                	mov    ecx,edi
  646af5:	e8 56 e7 fe ff       	call   0x635250
  646afa:	6a 01                	push   0x1
  646afc:	8b cf                	mov    ecx,edi
  646afe:	8b f0                	mov    esi,eax
  646b00:	e8 0b f4 ff ff       	call   0x645f10
  646b05:	89 73 04             	mov    DWORD PTR [ebx+0x4],esi
  646b08:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  646b0b:	5f                   	pop    edi
  646b0c:	89 32                	mov    DWORD PTR [edx],esi
  646b0e:	5e                   	pop    esi
  646b0f:	5b                   	pop    ebx
  646b10:	c2 08 00             	ret    0x8
  646b13:	cc                   	int3
  646b14:	cc                   	int3
  646b15:	cc                   	int3
  646b16:	cc                   	int3
  646b17:	cc                   	int3
  646b18:	cc                   	int3
  646b19:	cc                   	int3
  646b1a:	cc                   	int3
  646b1b:	cc                   	int3
  646b1c:	cc                   	int3
  646b1d:	cc                   	int3
  646b1e:	cc                   	int3
  646b1f:	cc                   	int3
  646b20:	53                   	push   ebx
  646b21:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  646b25:	56                   	push   esi
  646b26:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  646b2a:	57                   	push   edi
  646b2b:	8b f9                	mov    edi,ecx
  646b2d:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646b30:	3b 30                	cmp    esi,DWORD PTR [eax]
  646b32:	75 38                	jne    0x646b6c
  646b34:	3b d8                	cmp    ebx,eax
  646b36:	75 34                	jne    0x646b6c
  646b38:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  646b3b:	50                   	push   eax
  646b3c:	8b cf                	mov    ecx,edi
  646b3e:	e8 fd 92 ff ff       	call   0x63fe40
  646b43:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646b46:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  646b49:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646b4c:	c7 47 08 00 00 00 00 	mov    DWORD PTR [edi+0x8],0x0
  646b53:	89 00                	mov    DWORD PTR [eax],eax
  646b55:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646b58:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  646b5b:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  646b5e:	8b 11                	mov    edx,DWORD PTR [ecx]
  646b60:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  646b64:	5f                   	pop    edi
  646b65:	5e                   	pop    esi
  646b66:	89 10                	mov    DWORD PTR [eax],edx
  646b68:	5b                   	pop    ebx
  646b69:	c2 0c 00             	ret    0xc
  646b6c:	3b f3                	cmp    esi,ebx
  646b6e:	74 5b                	je     0x646bcb
  646b70:	8a 46 15             	mov    al,BYTE PTR [esi+0x15]
  646b73:	84 c0                	test   al,al
  646b75:	8b ce                	mov    ecx,esi
  646b77:	75 41                	jne    0x646bba
  646b79:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646b7c:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  646b7f:	84 d2                	test   dl,dl
  646b81:	75 1a                	jne    0x646b9d
  646b83:	8b f0                	mov    esi,eax
  646b85:	8b 06                	mov    eax,DWORD PTR [esi]
  646b87:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  646b8a:	84 d2                	test   dl,dl
  646b8c:	75 2c                	jne    0x646bba
  646b8e:	8b ff                	mov    edi,edi
  646b90:	8b f0                	mov    esi,eax
  646b92:	8b 06                	mov    eax,DWORD PTR [esi]
  646b94:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  646b97:	84 d2                	test   dl,dl
  646b99:	74 f5                	je     0x646b90
  646b9b:	eb 1d                	jmp    0x646bba
  646b9d:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  646ba0:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  646ba3:	84 d2                	test   dl,dl
  646ba5:	75 11                	jne    0x646bb8
  646ba7:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  646baa:	75 0c                	jne    0x646bb8
  646bac:	8b f0                	mov    esi,eax
  646bae:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  646bb1:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  646bb4:	84 d2                	test   dl,dl
  646bb6:	74 ef                	je     0x646ba7
  646bb8:	8b f0                	mov    esi,eax
  646bba:	51                   	push   ecx
  646bbb:	8d 44 24 18          	lea    eax,[esp+0x18]
  646bbf:	50                   	push   eax
  646bc0:	8b cf                	mov    ecx,edi
  646bc2:	e8 e9 f3 ff ff       	call   0x645fb0
  646bc7:	3b f3                	cmp    esi,ebx
  646bc9:	75 a5                	jne    0x646b70
  646bcb:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  646bcf:	5f                   	pop    edi
  646bd0:	89 30                	mov    DWORD PTR [eax],esi
  646bd2:	5e                   	pop    esi
  646bd3:	5b                   	pop    ebx
  646bd4:	c2 0c 00             	ret    0xc
  646bd7:	cc                   	int3
  646bd8:	cc                   	int3
  646bd9:	cc                   	int3
  646bda:	cc                   	int3
  646bdb:	cc                   	int3
  646bdc:	cc                   	int3
  646bdd:	cc                   	int3
  646bde:	cc                   	int3
  646bdf:	cc                   	int3
  646be0:	51                   	push   ecx
  646be1:	56                   	push   esi
  646be2:	8b f1                	mov    esi,ecx
  646be4:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  646be7:	8b 08                	mov    ecx,DWORD PTR [eax]
  646be9:	57                   	push   edi
  646bea:	50                   	push   eax
  646beb:	51                   	push   ecx
  646bec:	8d 44 24 10          	lea    eax,[esp+0x10]
  646bf0:	50                   	push   eax
  646bf1:	8b ce                	mov    ecx,esi
  646bf3:	e8 28 ff ff ff       	call   0x646b20
  646bf8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  646bfb:	33 ff                	xor    edi,edi
  646bfd:	3b c7                	cmp    eax,edi
  646bff:	74 12                	je     0x646c13
  646c01:	68 10 0f 89 00       	push   0x890f10
  646c06:	6a 18                	push   0x18
  646c08:	50                   	push   eax
  646c09:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646c0e:	e8 5d 97 f8 ff       	call   0x5d0370
  646c13:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  646c16:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  646c19:	5f                   	pop    edi
  646c1a:	5e                   	pop    esi
  646c1b:	59                   	pop    ecx
  646c1c:	c3                   	ret
  646c1d:	cc                   	int3
  646c1e:	cc                   	int3
  646c1f:	cc                   	int3
  646c20:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  646c24:	53                   	push   ebx
  646c25:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  646c29:	56                   	push   esi
  646c2a:	57                   	push   edi
  646c2b:	8b f9                	mov    edi,ecx
  646c2d:	8b 4b 04             	mov    ecx,DWORD PTR [ebx+0x4]
  646c30:	50                   	push   eax
  646c31:	51                   	push   ecx
  646c32:	53                   	push   ebx
  646c33:	8b cf                	mov    ecx,edi
  646c35:	e8 76 e7 fe ff       	call   0x6353b0
  646c3a:	6a 01                	push   0x1
  646c3c:	8b cf                	mov    ecx,edi
  646c3e:	8b f0                	mov    esi,eax
  646c40:	e8 eb f7 ff ff       	call   0x646430
  646c45:	89 73 04             	mov    DWORD PTR [ebx+0x4],esi
  646c48:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  646c4b:	5f                   	pop    edi
  646c4c:	89 32                	mov    DWORD PTR [edx],esi
  646c4e:	5e                   	pop    esi
  646c4f:	5b                   	pop    ebx
  646c50:	c2 08 00             	ret    0x8
  646c53:	cc                   	int3
  646c54:	cc                   	int3
  646c55:	cc                   	int3
  646c56:	cc                   	int3
  646c57:	cc                   	int3
  646c58:	cc                   	int3
  646c59:	cc                   	int3
  646c5a:	cc                   	int3
  646c5b:	cc                   	int3
  646c5c:	cc                   	int3
  646c5d:	cc                   	int3
  646c5e:	cc                   	int3
  646c5f:	cc                   	int3
  646c60:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  646c64:	53                   	push   ebx
  646c65:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  646c69:	56                   	push   esi
  646c6a:	57                   	push   edi
  646c6b:	8b f9                	mov    edi,ecx
  646c6d:	8b 4b 04             	mov    ecx,DWORD PTR [ebx+0x4]
  646c70:	50                   	push   eax
  646c71:	51                   	push   ecx
  646c72:	53                   	push   ebx
  646c73:	8b cf                	mov    ecx,edi
  646c75:	e8 c6 e7 fe ff       	call   0x635440
  646c7a:	6a 01                	push   0x1
  646c7c:	8b cf                	mov    ecx,edi
  646c7e:	8b f0                	mov    esi,eax
  646c80:	e8 4b f8 ff ff       	call   0x6464d0
  646c85:	89 73 04             	mov    DWORD PTR [ebx+0x4],esi
  646c88:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  646c8b:	5f                   	pop    edi
  646c8c:	89 32                	mov    DWORD PTR [edx],esi
  646c8e:	5e                   	pop    esi
  646c8f:	5b                   	pop    ebx
  646c90:	c2 08 00             	ret    0x8
  646c93:	cc                   	int3
  646c94:	cc                   	int3
  646c95:	cc                   	int3
  646c96:	cc                   	int3
  646c97:	cc                   	int3
  646c98:	cc                   	int3
  646c99:	cc                   	int3
  646c9a:	cc                   	int3
  646c9b:	cc                   	int3
  646c9c:	cc                   	int3
  646c9d:	cc                   	int3
  646c9e:	cc                   	int3
  646c9f:	cc                   	int3
  646ca0:	51                   	push   ecx
  646ca1:	55                   	push   ebp
  646ca2:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  646ca6:	56                   	push   esi
  646ca7:	57                   	push   edi
  646ca8:	8b f9                	mov    edi,ecx
  646caa:	8b 77 04             	mov    esi,DWORD PTR [edi+0x4]
  646cad:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  646cb0:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  646cb3:	84 d2                	test   dl,dl
  646cb5:	b1 01                	mov    cl,0x1
  646cb7:	88 4c 24 0c          	mov    BYTE PTR [esp+0xc],cl
  646cbb:	75 20                	jne    0x646cdd
  646cbd:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  646cc0:	3b 50 0c             	cmp    edx,DWORD PTR [eax+0xc]
  646cc3:	0f 92 c1             	setb   cl
  646cc6:	84 c9                	test   cl,cl
  646cc8:	8b f0                	mov    esi,eax
  646cca:	88 4c 24 0c          	mov    BYTE PTR [esp+0xc],cl
  646cce:	74 04                	je     0x646cd4
  646cd0:	8b 00                	mov    eax,DWORD PTR [eax]
  646cd2:	eb 03                	jmp    0x646cd7
  646cd4:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  646cd7:	80 78 15 00          	cmp    BYTE PTR [eax+0x15],0x0
  646cdb:	74 e3                	je     0x646cc0
  646cdd:	84 c9                	test   cl,cl
  646cdf:	8b d6                	mov    edx,esi
  646ce1:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  646ce5:	74 33                	je     0x646d1a
  646ce7:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  646cea:	3b 30                	cmp    esi,DWORD PTR [eax]
  646cec:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  646cf0:	75 1f                	jne    0x646d11
  646cf2:	55                   	push   ebp
  646cf3:	56                   	push   esi
  646cf4:	6a 01                	push   0x1
  646cf6:	51                   	push   ecx
  646cf7:	8b cf                	mov    ecx,edi
  646cf9:	e8 82 f5 ff ff       	call   0x646280
  646cfe:	8b 10                	mov    edx,DWORD PTR [eax]
  646d00:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  646d04:	5f                   	pop    edi
  646d05:	5e                   	pop    esi
  646d06:	c6 40 04 01          	mov    BYTE PTR [eax+0x4],0x1
  646d0a:	89 10                	mov    DWORD PTR [eax],edx
  646d0c:	5d                   	pop    ebp
  646d0d:	59                   	pop    ecx
  646d0e:	c2 08 00             	ret    0x8
  646d11:	e8 1a 2c fe ff       	call   0x629930
  646d16:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  646d1a:	8b 42 0c             	mov    eax,DWORD PTR [edx+0xc]
  646d1d:	3b 45 00             	cmp    eax,DWORD PTR [ebp+0x0]
  646d20:	73 26                	jae    0x646d48
  646d22:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  646d26:	55                   	push   ebp
  646d27:	56                   	push   esi
  646d28:	51                   	push   ecx
  646d29:	8d 54 24 24          	lea    edx,[esp+0x24]
  646d2d:	52                   	push   edx
  646d2e:	8b cf                	mov    ecx,edi
  646d30:	e8 4b f5 ff ff       	call   0x646280
  646d35:	8b 08                	mov    ecx,DWORD PTR [eax]
  646d37:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  646d3b:	5f                   	pop    edi
  646d3c:	5e                   	pop    esi
  646d3d:	89 08                	mov    DWORD PTR [eax],ecx
  646d3f:	c6 40 04 01          	mov    BYTE PTR [eax+0x4],0x1
  646d43:	5d                   	pop    ebp
  646d44:	59                   	pop    ecx
  646d45:	c2 08 00             	ret    0x8
  646d48:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  646d4c:	5f                   	pop    edi
  646d4d:	5e                   	pop    esi
  646d4e:	c6 40 04 00          	mov    BYTE PTR [eax+0x4],0x0
  646d52:	89 10                	mov    DWORD PTR [eax],edx
  646d54:	5d                   	pop    ebp
  646d55:	59                   	pop    ecx
  646d56:	c2 08 00             	ret    0x8
  646d59:	cc                   	int3
  646d5a:	cc                   	int3
  646d5b:	cc                   	int3
  646d5c:	cc                   	int3
  646d5d:	cc                   	int3
  646d5e:	cc                   	int3
  646d5f:	cc                   	int3
  646d60:	55                   	push   ebp
  646d61:	8b ec                	mov    ebp,esp
  646d63:	6a ff                	push   0xffffffff
  646d65:	68 50 9e 87 00       	push   0x879e50
  646d6a:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  646d70:	50                   	push   eax
  646d71:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  646d78:	83 ec 14             	sub    esp,0x14
  646d7b:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  646d7e:	53                   	push   ebx
  646d7f:	56                   	push   esi
  646d80:	8b f1                	mov    esi,ecx
  646d82:	8b 08                	mov    ecx,DWORD PTR [eax]
  646d84:	89 4d e8             	mov    DWORD PTR [ebp-0x18],ecx
  646d87:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  646d8a:	85 c9                	test   ecx,ecx
  646d8c:	57                   	push   edi
  646d8d:	89 65 f0             	mov    DWORD PTR [ebp-0x10],esp
  646d90:	89 75 e0             	mov    DWORD PTR [ebp-0x20],esi
  646d93:	75 04                	jne    0x646d99
  646d95:	33 ff                	xor    edi,edi
  646d97:	eb 0d                	jmp    0x646da6
  646d99:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  646d9c:	2b c1                	sub    eax,ecx
  646d9e:	c1 f8 02             	sar    eax,0x2
  646da1:	89 45 10             	mov    DWORD PTR [ebp+0x10],eax
  646da4:	8b f8                	mov    edi,eax
  646da6:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  646da9:	85 d2                	test   edx,edx
  646dab:	0f 84 28 02 00 00    	je     0x646fd9
  646db1:	85 c9                	test   ecx,ecx
  646db3:	75 04                	jne    0x646db9
  646db5:	33 c0                	xor    eax,eax
  646db7:	eb 08                	jmp    0x646dc1
  646db9:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646dbc:	2b c1                	sub    eax,ecx
  646dbe:	c1 f8 02             	sar    eax,0x2
  646dc1:	bb ff ff ff 3f       	mov    ebx,0x3fffffff
  646dc6:	2b d8                	sub    ebx,eax
  646dc8:	3b da                	cmp    ebx,edx
  646dca:	73 07                	jae    0x646dd3
  646dcc:	8b ce                	mov    ecx,esi
  646dce:	e8 4d fd fc ff       	call   0x616b20
  646dd3:	85 c9                	test   ecx,ecx
  646dd5:	75 04                	jne    0x646ddb
  646dd7:	33 c0                	xor    eax,eax
  646dd9:	eb 08                	jmp    0x646de3
  646ddb:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646dde:	2b c1                	sub    eax,ecx
  646de0:	c1 f8 02             	sar    eax,0x2
  646de3:	03 c2                	add    eax,edx
  646de5:	3b f8                	cmp    edi,eax
  646de7:	0f 83 36 01 00 00    	jae    0x646f23
  646ded:	8b c7                	mov    eax,edi
  646def:	d1 e8                	shr    eax,1
  646df1:	bb ff ff ff 3f       	mov    ebx,0x3fffffff
  646df6:	2b d8                	sub    ebx,eax
  646df8:	3b df                	cmp    ebx,edi
  646dfa:	73 09                	jae    0x646e05
  646dfc:	33 db                	xor    ebx,ebx
  646dfe:	89 5d 10             	mov    DWORD PTR [ebp+0x10],ebx
  646e01:	8b fb                	mov    edi,ebx
  646e03:	eb 07                	jmp    0x646e0c
  646e05:	03 f8                	add    edi,eax
  646e07:	89 7d 10             	mov    DWORD PTR [ebp+0x10],edi
  646e0a:	33 db                	xor    ebx,ebx
  646e0c:	3b cb                	cmp    ecx,ebx
  646e0e:	75 04                	jne    0x646e14
  646e10:	33 c0                	xor    eax,eax
  646e12:	eb 08                	jmp    0x646e1c
  646e14:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646e17:	2b c1                	sub    eax,ecx
  646e19:	c1 f8 02             	sar    eax,0x2
  646e1c:	03 c2                	add    eax,edx
  646e1e:	3b f8                	cmp    edi,eax
  646e20:	73 17                	jae    0x646e39
  646e22:	3b cb                	cmp    ecx,ebx
  646e24:	75 04                	jne    0x646e2a
  646e26:	33 c0                	xor    eax,eax
  646e28:	eb 08                	jmp    0x646e32
  646e2a:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646e2d:	2b c1                	sub    eax,ecx
  646e2f:	c1 f8 02             	sar    eax,0x2
  646e32:	03 c2                	add    eax,edx
  646e34:	89 45 10             	mov    DWORD PTR [ebp+0x10],eax
  646e37:	8b f8                	mov    edi,eax
  646e39:	3b fb                	cmp    edi,ebx
  646e3b:	74 18                	je     0x646e55
  646e3d:	53                   	push   ebx
  646e3e:	8d 14 bd 00 00 00 00 	lea    edx,[edi*4+0x0]
  646e45:	52                   	push   edx
  646e46:	b9 30 5b 92 00       	mov    ecx,0x925b30
  646e4b:	e8 80 bb f8 ff       	call   0x5d29d0
  646e50:	89 45 ec             	mov    DWORD PTR [ebp-0x14],eax
  646e53:	eb 03                	jmp    0x646e58
  646e55:	89 5d ec             	mov    DWORD PTR [ebp-0x14],ebx
  646e58:	8b 55 ec             	mov    edx,DWORD PTR [ebp-0x14]
  646e5b:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  646e5e:	c6 45 e4 00          	mov    BYTE PTR [ebp-0x1c],0x0
  646e62:	8b 4d e4             	mov    ecx,DWORD PTR [ebp-0x1c]
  646e65:	51                   	push   ecx
  646e66:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  646e69:	56                   	push   esi
  646e6a:	52                   	push   edx
  646e6b:	51                   	push   ecx
  646e6c:	50                   	push   eax
  646e6d:	89 5d fc             	mov    DWORD PTR [ebp-0x4],ebx
  646e70:	e8 8b 35 fe ff       	call   0x62a400
  646e75:	8b 5d 0c             	mov    ebx,DWORD PTR [ebp+0xc]
  646e78:	83 c4 14             	add    esp,0x14
  646e7b:	c6 45 e4 00          	mov    BYTE PTR [ebp-0x1c],0x0
  646e7f:	8b 55 e4             	mov    edx,DWORD PTR [ebp-0x1c]
  646e82:	52                   	push   edx
  646e83:	8b f8                	mov    edi,eax
  646e85:	56                   	push   esi
  646e86:	8d 45 e8             	lea    eax,[ebp-0x18]
  646e89:	50                   	push   eax
  646e8a:	53                   	push   ebx
  646e8b:	57                   	push   edi
  646e8c:	e8 2f 0a ff ff       	call   0x6378c0
  646e91:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  646e94:	83 c4 14             	add    esp,0x14
  646e97:	c6 45 0c 00          	mov    BYTE PTR [ebp+0xc],0x0
  646e9b:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  646e9e:	52                   	push   edx
  646e9f:	56                   	push   esi
  646ea0:	8d 04 9f             	lea    eax,[edi+ebx*4]
  646ea3:	50                   	push   eax
  646ea4:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  646ea7:	51                   	push   ecx
  646ea8:	50                   	push   eax
  646ea9:	e8 52 35 fe ff       	call   0x62a400
  646eae:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  646eb1:	83 c4 14             	add    esp,0x14
  646eb4:	85 c9                	test   ecx,ecx
  646eb6:	c7 45 fc ff ff ff ff 	mov    DWORD PTR [ebp-0x4],0xffffffff
  646ebd:	75 04                	jne    0x646ec3
  646ebf:	33 c0                	xor    eax,eax
  646ec1:	eb 08                	jmp    0x646ecb
  646ec3:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  646ec6:	2b c1                	sub    eax,ecx
  646ec8:	c1 f8 02             	sar    eax,0x2
  646ecb:	03 d8                	add    ebx,eax
  646ecd:	85 c9                	test   ecx,ecx
  646ecf:	74 11                	je     0x646ee2
  646ed1:	8b 56 0c             	mov    edx,DWORD PTR [esi+0xc]
  646ed4:	2b d1                	sub    edx,ecx
  646ed6:	c1 fa 02             	sar    edx,0x2
  646ed9:	52                   	push   edx
  646eda:	51                   	push   ecx
  646edb:	8b ce                	mov    ecx,esi
  646edd:	e8 3e 21 fc ff       	call   0x609020
  646ee2:	8b 45 ec             	mov    eax,DWORD PTR [ebp-0x14]
  646ee5:	8b 4d 10             	mov    ecx,DWORD PTR [ebp+0x10]
  646ee8:	8d 14 88             	lea    edx,[eax+ecx*4]
  646eeb:	8d 0c 98             	lea    ecx,[eax+ebx*4]
  646eee:	89 56 0c             	mov    DWORD PTR [esi+0xc],edx
  646ef1:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  646ef4:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  646ef7:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  646efa:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  646f01:	5f                   	pop    edi
  646f02:	5e                   	pop    esi
  646f03:	5b                   	pop    ebx
  646f04:	8b e5                	mov    esp,ebp
  646f06:	5d                   	pop    ebp
  646f07:	c2 0c 00             	ret    0xc
  646f0a:	8b 55 10             	mov    edx,DWORD PTR [ebp+0x10]
  646f0d:	8b 45 ec             	mov    eax,DWORD PTR [ebp-0x14]
  646f10:	8b 4d e0             	mov    ecx,DWORD PTR [ebp-0x20]
  646f13:	52                   	push   edx
  646f14:	50                   	push   eax
  646f15:	e8 06 21 fc ff       	call   0x609020
  646f1a:	6a 00                	push   0x0
  646f1c:	6a 00                	push   0x0
  646f1e:	e8 8d e7 17 00       	call   0x7c56b0
  646f23:	8b 5e 08             	mov    ebx,DWORD PTR [esi+0x8]
  646f26:	8b 7d 08             	mov    edi,DWORD PTR [ebp+0x8]
  646f29:	8b cb                	mov    ecx,ebx
  646f2b:	2b cf                	sub    ecx,edi
  646f2d:	c1 f9 02             	sar    ecx,0x2
  646f30:	3b ca                	cmp    ecx,edx
  646f32:	73 69                	jae    0x646f9d
  646f34:	8d 04 95 00 00 00 00 	lea    eax,[edx*4+0x0]
  646f3b:	89 45 08             	mov    DWORD PTR [ebp+0x8],eax
  646f3e:	03 c7                	add    eax,edi
  646f40:	50                   	push   eax
  646f41:	53                   	push   ebx
  646f42:	57                   	push   edi
  646f43:	8b ce                	mov    ecx,esi
  646f45:	e8 a6 c9 ff ff       	call   0x6438f0
  646f4a:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  646f4d:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  646f50:	8d 55 e8             	lea    edx,[ebp-0x18]
  646f53:	52                   	push   edx
  646f54:	8b d1                	mov    edx,ecx
  646f56:	2b d7                	sub    edx,edi
  646f58:	c1 fa 02             	sar    edx,0x2
  646f5b:	2b c2                	sub    eax,edx
  646f5d:	50                   	push   eax
  646f5e:	51                   	push   ecx
  646f5f:	8b ce                	mov    ecx,esi
  646f61:	c7 45 fc 02 00 00 00 	mov    DWORD PTR [ebp-0x4],0x2
  646f68:	e8 23 d8 ff ff       	call   0x644790
  646f6d:	8b 5e 08             	mov    ebx,DWORD PTR [esi+0x8]
  646f70:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  646f73:	03 d8                	add    ebx,eax
  646f75:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  646f78:	8d 4d e8             	lea    ecx,[ebp-0x18]
  646f7b:	8b f3                	mov    esi,ebx
  646f7d:	51                   	push   ecx
  646f7e:	2b f0                	sub    esi,eax
  646f80:	56                   	push   esi
  646f81:	57                   	push   edi
  646f82:	e8 b9 2d fe ff       	call   0x629d40
  646f87:	83 c4 0c             	add    esp,0xc
  646f8a:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  646f8d:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  646f94:	5f                   	pop    edi
  646f95:	5e                   	pop    esi
  646f96:	5b                   	pop    ebx
  646f97:	8b e5                	mov    esp,ebp
  646f99:	5d                   	pop    ebp
  646f9a:	c2 0c 00             	ret    0xc
  646f9d:	8d 0c 95 00 00 00 00 	lea    ecx,[edx*4+0x0]
  646fa4:	53                   	push   ebx
  646fa5:	8b c3                	mov    eax,ebx
  646fa7:	2b c1                	sub    eax,ecx
  646fa9:	53                   	push   ebx
  646faa:	89 4d 08             	mov    DWORD PTR [ebp+0x8],ecx
  646fad:	50                   	push   eax
  646fae:	8b ce                	mov    ecx,esi
  646fb0:	89 45 0c             	mov    DWORD PTR [ebp+0xc],eax
  646fb3:	e8 38 c9 ff ff       	call   0x6438f0
  646fb8:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  646fbb:	53                   	push   ebx
  646fbc:	52                   	push   edx
  646fbd:	57                   	push   edi
  646fbe:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  646fc1:	e8 7a 07 ff ff       	call   0x637740
  646fc6:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  646fc9:	8d 45 e8             	lea    eax,[ebp-0x18]
  646fcc:	50                   	push   eax
  646fcd:	03 cf                	add    ecx,edi
  646fcf:	51                   	push   ecx
  646fd0:	57                   	push   edi
  646fd1:	e8 6a 2d fe ff       	call   0x629d40
  646fd6:	83 c4 18             	add    esp,0x18
  646fd9:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  646fdc:	5f                   	pop    edi
  646fdd:	5e                   	pop    esi
  646fde:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  646fe5:	5b                   	pop    ebx
  646fe6:	8b e5                	mov    esp,ebp
  646fe8:	5d                   	pop    ebp
  646fe9:	c2 0c 00             	ret    0xc
  646fec:	cc                   	int3
  646fed:	cc                   	int3
  646fee:	cc                   	int3
  646fef:	cc                   	int3
  646ff0:	56                   	push   esi
  646ff1:	8b f1                	mov    esi,ecx
  646ff3:	e8 78 f5 ff ff       	call   0x646570
  646ff8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  646ffd:	74 11                	je     0x647010
  646fff:	8b         	mov    ecx,DWORD PTR ds:0x920394
