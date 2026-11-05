
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00509000 <.text+0x108000>:
  509000:	94                   	xchg   esp,eax
  509001:	24 80                	and    al,0x80
  509003:	00 00                	add    BYTE PTR [eax],al
  509005:	00 52 db             	add    BYTE PTR [edx-0x25],dl
  509008:	44                   	inc    esp
  509009:	24 30                	and    al,0x30
  50900b:	8d 84 24 c8 00 00 00 	lea    eax,[esp+0xc8]
  509012:	d9 44 24 78          	fld    DWORD PTR [esp+0x78]
  509016:	50                   	push   eax
  509017:	d8 0d 60 87 89 00    	fmul   DWORD PTR ds:0x898760
  50901d:	de f9                	fdivp  st(1),st
  50901f:	d8 2d 6c 09 89 00    	fsubr  DWORD PTR ds:0x89096c
  509025:	d9 c0                	fld    st(0)
  509027:	d8 c9                	fmul   st,st(1)
  509029:	d9 94 24 d0 00 00 00 	fst    DWORD PTR [esp+0xd0]
  509030:	d8 c9                	fmul   st,st(1)
  509032:	d9 9c 24 cc 00 00 00 	fstp   DWORD PTR [esp+0xcc]
  509039:	d9 9c 24 d4 00 00 00 	fstp   DWORD PTR [esp+0xd4]
  509040:	e8 cb 14 ff ff       	call   0x4fa510
  509045:	0f b6 56 6e          	movzx  edx,BYTE PTR [esi+0x6e]
  509049:	8b 8c 24 dc 00 00 00 	mov    ecx,DWORD PTR [esp+0xdc]
  509050:	89 54 24 34          	mov    DWORD PTR [esp+0x34],edx
  509054:	83 c4 1c             	add    esp,0x1c
  509057:	89 4e 0c             	mov    DWORD PTR [esi+0xc],ecx
  50905a:	db 44 24 18          	fild   DWORD PTR [esp+0x18]
  50905e:	d8 0d d0 9d 89 00    	fmul   DWORD PTR ds:0x899dd0
  509064:	d8 0d 64 88 89 00    	fmul   DWORD PTR ds:0x898864
  50906a:	e8 11 bb 2b 00       	call   0x7c4b80
  50906f:	8b d8                	mov    ebx,eax
  509071:	0f b6 46 6f          	movzx  eax,BYTE PTR [esi+0x6f]
  509075:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  509079:	db 44 24 18          	fild   DWORD PTR [esp+0x18]
  50907d:	d8 0d d0 9d 89 00    	fmul   DWORD PTR ds:0x899dd0
  509083:	d8 8c 24 c4 00 00 00 	fmul   DWORD PTR [esp+0xc4]
  50908a:	d8 84 24 c4 00 00 00 	fadd   DWORD PTR [esp+0xc4]
  509091:	e8 ea ba 2b 00       	call   0x7c4b80
  509096:	f6 c3 01             	test   bl,0x1
  509099:	75 04                	jne    0x50909f
  50909b:	03 d8                	add    ebx,eax
  50909d:	eb 02                	jmp    0x5090a1
  50909f:	2b d8                	sub    ebx,eax
  5090a1:	8b 54 24 7c          	mov    edx,DWORD PTR [esp+0x7c]
  5090a5:	8d 4c 24 50          	lea    ecx,[esp+0x50]
  5090a9:	51                   	push   ecx
  5090aa:	52                   	push   edx
  5090ab:	8d 84 24 b8 00 00 00 	lea    eax,[esp+0xb8]
  5090b2:	50                   	push   eax
  5090b3:	66 89 5e 6a          	mov    WORD PTR [esi+0x6a],bx
  5090b7:	e8 54 14 ff ff       	call   0x4fa510
  5090bc:	d9 44 24 5c          	fld    DWORD PTR [esp+0x5c]
  5090c0:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  5090c6:	83 c4 0c             	add    esp,0xc
  5090c9:	d9 5c 24 50          	fstp   DWORD PTR [esp+0x50]
  5090cd:	d9 44 24 54          	fld    DWORD PTR [esp+0x54]
  5090d1:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  5090d7:	d9 5c 24 54          	fstp   DWORD PTR [esp+0x54]
  5090db:	d9 44 24 58          	fld    DWORD PTR [esp+0x58]
  5090df:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  5090e5:	d9 5c 24 58          	fstp   DWORD PTR [esp+0x58]
  5090e9:	d9 44 24 5c          	fld    DWORD PTR [esp+0x5c]
  5090ed:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  5090f3:	d9 5c 24 5c          	fstp   DWORD PTR [esp+0x5c]
  5090f7:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  5090fb:	e8 80 ba 2b 00       	call   0x7c4b80
  509100:	85 c0                	test   eax,eax
  509102:	7f 04                	jg     0x509108
  509104:	33 c0                	xor    eax,eax
  509106:	eb 0f                	jmp    0x509117
  509108:	3d ff 00 00 00       	cmp    eax,0xff
  50910d:	c7 44 24 20 ff 00 00 	mov    DWORD PTR [esp+0x20],0xff
  509114:	00 
  509115:	7f 04                	jg     0x50911b
  509117:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  50911b:	d9 44 24 54          	fld    DWORD PTR [esp+0x54]
  50911f:	e8 5c ba 2b 00       	call   0x7c4b80
  509124:	85 c0                	test   eax,eax
  509126:	7f 04                	jg     0x50912c
  509128:	33 c0                	xor    eax,eax
  50912a:	eb 0c                	jmp    0x509138
  50912c:	3d ff 00 00 00       	cmp    eax,0xff
  509131:	bb ff 00 00 00       	mov    ebx,0xff
  509136:	7f 02                	jg     0x50913a
  509138:	8b d8                	mov    ebx,eax
  50913a:	d9 44 24 58          	fld    DWORD PTR [esp+0x58]
  50913e:	e8 3d ba 2b 00       	call   0x7c4b80
  509143:	85 c0                	test   eax,eax
  509145:	0f 8e a0 00 00 00    	jle    0x5091eb
  50914b:	3d ff 00 00 00       	cmp    eax,0xff
  509150:	8b f8                	mov    edi,eax
  509152:	7e 05                	jle    0x509159
  509154:	bf ff 00 00 00       	mov    edi,0xff
  509159:	d9 44 24 5c          	fld    DWORD PTR [esp+0x5c]
  50915d:	e8 1e ba 2b 00       	call   0x7c4b80
  509162:	85 c0                	test   eax,eax
  509164:	0f 8e 88 00 00 00    	jle    0x5091f2
  50916a:	3d ff 00 00 00       	cmp    eax,0xff
  50916f:	8b c8                	mov    ecx,eax
  509171:	7e 05                	jle    0x509178
  509173:	b9 ff 00 00 00       	mov    ecx,0xff
  509178:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  50917c:	8b d1                	mov    edx,ecx
  50917e:	c1 e2 08             	shl    edx,0x8
  509181:	0b d0                	or     edx,eax
  509183:	c1 e2 08             	shl    edx,0x8
  509186:	0b d3                	or     edx,ebx
  509188:	c1 e2 08             	shl    edx,0x8
  50918b:	0b d7                	or     edx,edi
  50918d:	89 56 08             	mov    DWORD PTR [esi+0x8],edx
  509190:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  509194:	8b 42 7c             	mov    eax,DWORD PTR [edx+0x7c]
  509197:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50919a:	8a 98 11 01 00 00    	mov    bl,BYTE PTR [eax+0x111]
  5091a0:	84 db                	test   bl,bl
  5091a2:	75 52                	jne    0x5091f6
  5091a4:	0f be 80 10 01 00 00 	movsx  eax,BYTE PTR [eax+0x110]
  5091ab:	3b c8                	cmp    ecx,eax
  5091ad:	77 47                	ja     0x5091f6
  5091af:	0f b7 7a 1e          	movzx  edi,WORD PTR [edx+0x1e]
  5091b3:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  5091b7:	8b 5c b9 04          	mov    ebx,DWORD PTR [ecx+edi*4+0x4]
  5091bb:	8b c6                	mov    eax,esi
  5091bd:	8b 36                	mov    esi,DWORD PTR [esi]
  5091bf:	4b                   	dec    ebx
  5091c0:	89 5c b9 04          	mov    DWORD PTR [ecx+edi*4+0x4],ebx
  5091c4:	ff 09                	dec    DWORD PTR [ecx]
  5091c6:	66 ff 4a 1c          	dec    WORD PTR [edx+0x1c]
  5091ca:	8b 08                	mov    ecx,DWORD PTR [eax]
  5091cc:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  5091cf:	89 0a                	mov    DWORD PTR [edx],ecx
  5091d1:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  5091d4:	8b 0d 60 60 91 00    	mov    ecx,DWORD PTR ds:0x916060
  5091da:	50                   	push   eax
  5091db:	51                   	push   ecx
  5091dc:	e8 bf aa f5 ff       	call   0x463ca0
  5091e1:	8b 5c 24 30          	mov    ebx,DWORD PTR [esp+0x30]
  5091e5:	8b 7c 24 24          	mov    edi,DWORD PTR [esp+0x24]
  5091e9:	eb 45                	jmp    0x509230
  5091eb:	33 ff                	xor    edi,edi
  5091ed:	e9 67 ff ff ff       	jmp    0x509159
  5091f2:	33 c9                	xor    ecx,ecx
  5091f4:	eb 82                	jmp    0x509178
  5091f6:	8b 36                	mov    esi,DWORD PTR [esi]
  5091f8:	8b 5c 24 28          	mov    ebx,DWORD PTR [esp+0x28]
  5091fc:	8b 7c 24 1c          	mov    edi,DWORD PTR [esp+0x1c]
  509200:	eb 31                	jmp    0x509233
  509202:	0f b7 4f 1e          	movzx  ecx,WORD PTR [edi+0x1e]
  509206:	8b 54 8b 04          	mov    edx,DWORD PTR [ebx+ecx*4+0x4]
  50920a:	4a                   	dec    edx
  50920b:	8b c6                	mov    eax,esi
  50920d:	8b 36                	mov    esi,DWORD PTR [esi]
  50920f:	89 54 8b 04          	mov    DWORD PTR [ebx+ecx*4+0x4],edx
  509213:	ff 0b                	dec    DWORD PTR [ebx]
  509215:	66 ff 4f 1c          	dec    WORD PTR [edi+0x1c]
  509219:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50921c:	8b 08                	mov    ecx,DWORD PTR [eax]
  50921e:	89 0a                	mov    DWORD PTR [edx],ecx
  509220:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  509223:	8b 15 60 60 91 00    	mov    edx,DWORD PTR ds:0x916060
  509229:	50                   	push   eax
  50922a:	52                   	push   edx
  50922b:	e8 70 aa f5 ff       	call   0x463ca0
  509230:	83 c4 08             	add    esp,0x8
  509233:	8d 87 80 00 00 00    	lea    eax,[edi+0x80]
  509239:	3b f0                	cmp    esi,eax
  50923b:	0f 85 5f fb ff ff    	jne    0x508da0
  509241:	8b 74 24 4c          	mov    esi,DWORD PTR [esp+0x4c]
  509245:	8b 3f                	mov    edi,DWORD PTR [edi]
  509247:	8d 46 08             	lea    eax,[esi+0x8]
  50924a:	3b f8                	cmp    edi,eax
  50924c:	89 7c 24 1c          	mov    DWORD PTR [esp+0x1c],edi
  509250:	0f 85 c7 fa ff ff    	jne    0x508d1d
  509256:	8b 36                	mov    esi,DWORD PTR [esi]
  509258:	8d 83 78 03 00 00    	lea    eax,[ebx+0x378]
  50925e:	3b f0                	cmp    esi,eax
  509260:	89 74 24 4c          	mov    DWORD PTR [esp+0x4c],esi
  509264:	0f 85 45 fa ff ff    	jne    0x508caf
  50926a:	5f                   	pop    edi
  50926b:	5e                   	pop    esi
  50926c:	5b                   	pop    ebx
  50926d:	8b e5                	mov    esp,ebp
  50926f:	5d                   	pop    ebp
  509270:	c2 04 00             	ret    0x4
  509273:	cc                   	int3
  509274:	cc                   	int3
  509275:	cc                   	int3
  509276:	cc                   	int3
  509277:	cc                   	int3
  509278:	cc                   	int3
  509279:	cc                   	int3
  50927a:	cc                   	int3
  50927b:	cc                   	int3
  50927c:	cc                   	int3
  50927d:	cc                   	int3
  50927e:	cc                   	int3
  50927f:	cc                   	int3
  509280:	56                   	push   esi
  509281:	57                   	push   edi
  509282:	8b f9                	mov    edi,ecx
  509284:	8b 37                	mov    esi,DWORD PTR [edi]
  509286:	3b f7                	cmp    esi,edi
  509288:	74 26                	je     0x5092b0
  50928a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  509290:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  509293:	8b 06                	mov    eax,DWORD PTR [esi]
  509295:	89 01                	mov    DWORD PTR [ecx],eax
  509297:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50929a:	8b ce                	mov    ecx,esi
  50929c:	e8 bf e4 ff ff       	call   0x507760
  5092a1:	56                   	push   esi
  5092a2:	e8 59 98 14 00       	call   0x652b00
  5092a7:	8b 37                	mov    esi,DWORD PTR [edi]
  5092a9:	83 c4 04             	add    esp,0x4
  5092ac:	3b f7                	cmp    esi,edi
  5092ae:	75 e0                	jne    0x509290
  5092b0:	5f                   	pop    edi
  5092b1:	5e                   	pop    esi
  5092b2:	c3                   	ret
  5092b3:	cc                   	int3
  5092b4:	cc                   	int3
  5092b5:	cc                   	int3
  5092b6:	cc                   	int3
  5092b7:	cc                   	int3
  5092b8:	cc                   	int3
  5092b9:	cc                   	int3
  5092ba:	cc                   	int3
  5092bb:	cc                   	int3
  5092bc:	cc                   	int3
  5092bd:	cc                   	int3
  5092be:	cc                   	int3
  5092bf:	cc                   	int3
  5092c0:	56                   	push   esi
  5092c1:	8b f1                	mov    esi,ecx
  5092c3:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5092c6:	85 c0                	test   eax,eax
  5092c8:	74 19                	je     0x5092e3
  5092ca:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  5092cd:	2b c8                	sub    ecx,eax
  5092cf:	c1 f9 03             	sar    ecx,0x3
  5092d2:	6a 00                	push   0x0
  5092d4:	c1 e1 03             	shl    ecx,0x3
  5092d7:	51                   	push   ecx
  5092d8:	50                   	push   eax
  5092d9:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5092de:	e8 8d 70 0c 00       	call   0x5d0370
  5092e3:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  5092ea:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  5092f1:	c7 46 0c 00 00 00 00 	mov    DWORD PTR [esi+0xc],0x0
  5092f8:	5e                   	pop    esi
  5092f9:	c3                   	ret
  5092fa:	cc                   	int3
  5092fb:	cc                   	int3
  5092fc:	cc                   	int3
  5092fd:	cc                   	int3
  5092fe:	cc                   	int3
  5092ff:	cc                   	int3
  509300:	56                   	push   esi
  509301:	8b 71 08             	mov    esi,DWORD PTR [ecx+0x8]
  509304:	57                   	push   edi
  509305:	8b 7c 24 10          	mov    edi,DWORD PTR [esp+0x10]
  509309:	8d 47 08             	lea    eax,[edi+0x8]
  50930c:	3b c6                	cmp    eax,esi
  50930e:	74 19                	je     0x509329
  509310:	8d 50 f8             	lea    edx,[eax-0x8]
  509313:	53                   	push   ebx
  509314:	8b 18                	mov    ebx,DWORD PTR [eax]
  509316:	89 1a                	mov    DWORD PTR [edx],ebx
  509318:	8b 58 04             	mov    ebx,DWORD PTR [eax+0x4]
  50931b:	89 5a 04             	mov    DWORD PTR [edx+0x4],ebx
  50931e:	83 c0 08             	add    eax,0x8
  509321:	83 c2 08             	add    edx,0x8
  509324:	3b c6                	cmp    eax,esi
  509326:	75 ec                	jne    0x509314
  509328:	5b                   	pop    ebx
  509329:	83 41 08 f8          	add    DWORD PTR [ecx+0x8],0xfffffff8
  50932d:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  509331:	89 38                	mov    DWORD PTR [eax],edi
  509333:	5f                   	pop    edi
  509334:	5e                   	pop    esi
  509335:	c2 08 00             	ret    0x8
  509338:	cc                   	int3
  509339:	cc                   	int3
  50933a:	cc                   	int3
  50933b:	cc                   	int3
  50933c:	cc                   	int3
  50933d:	cc                   	int3
  50933e:	cc                   	int3
  50933f:	cc                   	int3
  509340:	56                   	push   esi
  509341:	8b 31                	mov    esi,DWORD PTR [ecx]
  509343:	e8 48 b6 ff ff       	call   0x504990
  509348:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  50934c:	89 30                	mov    DWORD PTR [eax],esi
  50934e:	5e                   	pop    esi
  50934f:	c2 08 00             	ret    0x8
  509352:	cc                   	int3
  509353:	cc                   	int3
  509354:	cc                   	int3
  509355:	cc                   	int3
  509356:	cc                   	int3
  509357:	cc                   	int3
  509358:	cc                   	int3
  509359:	cc                   	int3
  50935a:	cc                   	int3
  50935b:	cc                   	int3
  50935c:	cc                   	int3
  50935d:	cc                   	int3
  50935e:	cc                   	int3
  50935f:	cc                   	int3
  509360:	56                   	push   esi
  509361:	8b f1                	mov    esi,ecx
  509363:	e8 a8 ef ff ff       	call   0x508310
  509368:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  50936d:	74 09                	je     0x509378
  50936f:	56                   	push   esi
  509370:	e8 8b 97 14 00       	call   0x652b00
  509375:	83 c4 04             	add    esp,0x4
  509378:	8b c6                	mov    eax,esi
  50937a:	5e                   	pop    esi
  50937b:	c2 04 00             	ret    0x4
  50937e:	cc                   	int3
  50937f:	cc                   	int3
  509380:	56                   	push   esi
  509381:	8b f1                	mov    esi,ecx
  509383:	e8 28 f0 ff ff       	call   0x5083b0
  509388:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  50938d:	74 09                	je     0x509398
  50938f:	56                   	push   esi
  509390:	e8 6b 97 14 00       	call   0x652b00
  509395:	83 c4 04             	add    esp,0x4
  509398:	8b c6                	mov    eax,esi
  50939a:	5e                   	pop    esi
  50939b:	c2 04 00             	ret    0x4
  50939e:	cc                   	int3
  50939f:	cc                   	int3
  5093a0:	56                   	push   esi
  5093a1:	8b f1                	mov    esi,ecx
  5093a3:	e8 18 f0 ff ff       	call   0x5083c0
  5093a8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  5093ad:	74 09                	je     0x5093b8
  5093af:	56                   	push   esi
  5093b0:	e8 4b 97 14 00       	call   0x652b00
  5093b5:	83 c4 04             	add    esp,0x4
  5093b8:	8b c6                	mov    eax,esi
  5093ba:	5e                   	pop    esi
  5093bb:	c2 04 00             	ret    0x4
  5093be:	cc                   	int3
  5093bf:	cc                   	int3
  5093c0:	56                   	push   esi
  5093c1:	8b f1                	mov    esi,ecx
  5093c3:	e8 28 b4 ff ff       	call   0x5047f0
  5093c8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  5093cb:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  5093cf:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5093d2:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  5093d5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5093d8:	89 00                	mov    DWORD PTR [eax],eax
  5093da:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  5093dd:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  5093e0:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  5093e7:	8b c6                	mov    eax,esi
  5093e9:	5e                   	pop    esi
  5093ea:	c2 08 00             	ret    0x8
  5093ed:	cc                   	int3
  5093ee:	cc                   	int3
  5093ef:	cc                   	int3
  5093f0:	56                   	push   esi
  5093f1:	8b f1                	mov    esi,ecx
  5093f3:	e8 f8 b4 ff ff       	call   0x5048f0
  5093f8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  5093fb:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  5093ff:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  509402:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  509405:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  509408:	89 00                	mov    DWORD PTR [eax],eax
  50940a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50940d:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  509410:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  509417:	8b c6                	mov    eax,esi
  509419:	5e                   	pop    esi
  50941a:	c2 08 00             	ret    0x8
  50941d:	cc                   	int3
  50941e:	cc                   	int3
  50941f:	cc                   	int3
  509420:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  509424:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  509428:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50942c:	56                   	push   esi
  50942d:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  509431:	6a 00                	push   0x0
  509433:	50                   	push   eax
  509434:	51                   	push   ecx
  509435:	52                   	push   edx
  509436:	56                   	push   esi
  509437:	e8 84 f0 ff ff       	call   0x5084c0
  50943c:	83 c4 14             	add    esp,0x14
  50943f:	8b c6                	mov    eax,esi
  509441:	5e                   	pop    esi
  509442:	c3                   	ret
  509443:	cc                   	int3
  509444:	cc                   	int3
  509445:	cc                   	int3
  509446:	cc                   	int3
  509447:	cc                   	int3
  509448:	cc                   	int3
  509449:	cc                   	int3
  50944a:	cc                   	int3
  50944b:	cc                   	int3
  50944c:	cc                   	int3
  50944d:	cc                   	int3
  50944e:	cc                   	int3
  50944f:	cc                   	int3
  509450:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  509454:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  509458:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50945c:	56                   	push   esi
  50945d:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  509461:	6a 00                	push   0x0
  509463:	50                   	push   eax
  509464:	51                   	push   ecx
  509465:	52                   	push   edx
  509466:	56                   	push   esi
  509467:	e8 a4 f0 ff ff       	call   0x508510
  50946c:	83 c4 14             	add    esp,0x14
  50946f:	8b c6                	mov    eax,esi
  509471:	5e                   	pop    esi
  509472:	c3                   	ret
  509473:	cc                   	int3
  509474:	cc                   	int3
  509475:	cc                   	int3
  509476:	cc                   	int3
  509477:	cc                   	int3
  509478:	cc                   	int3
  509479:	cc                   	int3
  50947a:	cc                   	int3
  50947b:	cc                   	int3
  50947c:	cc                   	int3
  50947d:	cc                   	int3
  50947e:	cc                   	int3
  50947f:	cc                   	int3
  509480:	56                   	push   esi
  509481:	8b f1                	mov    esi,ecx
  509483:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  509486:	85 c0                	test   eax,eax
  509488:	74 19                	je     0x5094a3
  50948a:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  50948d:	2b c8                	sub    ecx,eax
  50948f:	c1 f9 03             	sar    ecx,0x3
  509492:	6a 00                	push   0x0
  509494:	c1 e1 03             	shl    ecx,0x3
  509497:	51                   	push   ecx
  509498:	50                   	push   eax
  509499:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50949e:	e8 cd 6e 0c 00       	call   0x5d0370
  5094a3:	c7 46 04 00 00 00 00 	mov    DWORD PTR [esi+0x4],0x0
  5094aa:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  5094b1:	c7 46 0c 00 00 00 00 	mov    DWORD PTR [esi+0xc],0x0
  5094b8:	5e                   	pop    esi
  5094b9:	c3                   	ret
  5094ba:	cc                   	int3
  5094bb:	cc                   	int3
  5094bc:	cc                   	int3
  5094bd:	cc                   	int3
  5094be:	cc                   	int3
  5094bf:	cc                   	int3
  5094c0:	6a ff                	push   0xffffffff
  5094c2:	68 2b df 86 00       	push   0x86df2b
  5094c7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  5094cd:	50                   	push   eax
  5094ce:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  5094d5:	51                   	push   ecx
  5094d6:	56                   	push   esi
  5094d7:	8b f1                	mov    esi,ecx
  5094d9:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  5094dd:	6a 01                	push   0x1
  5094df:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  5094e6:	00 
  5094e7:	e8 b4 f6 ff ff       	call   0x508ba0
  5094ec:	56                   	push   esi
  5094ed:	b9 38 6a 91 00       	mov    ecx,0x916a38
  5094f2:	e8 a9 3e f5 ff       	call   0x45d3a0
  5094f7:	85 c0                	test   eax,eax
  5094f9:	74 10                	je     0x50950b
  5094fb:	ff 0d 50 6a 91 00    	dec    DWORD PTR ds:0x916a50
  509501:	8b 06                	mov    eax,DWORD PTR [esi]
  509503:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  509506:	89 01                	mov    DWORD PTR [ecx],eax
  509508:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50950b:	8b 4e 60             	mov    ecx,DWORD PTR [esi+0x60]
  50950e:	85 c9                	test   ecx,ecx
  509510:	74 0e                	je     0x509520
  509512:	8b 46 6c             	mov    eax,DWORD PTR [esi+0x6c]
  509515:	85 c0                	test   eax,eax
  509517:	74 07                	je     0x509520
  509519:	56                   	push   esi
  50951a:	51                   	push   ecx
  50951b:	ff d0                	call   eax
  50951d:	83 c4 08             	add    esp,0x8
  509520:	8d 4e 08             	lea    ecx,[esi+0x8]
  509523:	c7 44 24 10 ff ff ff 	mov    DWORD PTR [esp+0x10],0xffffffff
  50952a:	ff 
  50952b:	e8 80 ec ff ff       	call   0x5081b0
  509530:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  509534:	5e                   	pop    esi
  509535:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50953c:	83 c4 10             	add    esp,0x10
  50953f:	c3                   	ret
  509540:	83 ec 08             	sub    esp,0x8
  509543:	56                   	push   esi
  509544:	8b b1 a0 03 00 00    	mov    esi,DWORD PTR [ecx+0x3a0]
  50954a:	8b 89 9c 03 00 00    	mov    ecx,DWORD PTR [ecx+0x39c]
  509550:	57                   	push   edi
  509551:	8b 7c 24 14          	mov    edi,DWORD PTR [esp+0x14]
  509555:	6a 00                	push   0x0
  509557:	8d 44 24 0c          	lea    eax,[esp+0xc]
  50955b:	50                   	push   eax
  50955c:	56                   	push   esi
  50955d:	51                   	push   ecx
  50955e:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  509562:	51                   	push   ecx
  509563:	89 7c 24 1c          	mov    DWORD PTR [esp+0x1c],edi
  509567:	c7 44 24 20 00 00 00 	mov    DWORD PTR [esp+0x20],0x0
  50956e:	00 
  50956f:	e8 4c ef ff ff       	call   0x5084c0
  509574:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  509578:	83 c4 14             	add    esp,0x14
  50957b:	3b c6                	cmp    eax,esi
  50957d:	74 0f                	je     0x50958e
  50957f:	39 38                	cmp    DWORD PTR [eax],edi
  509581:	75 0b                	jne    0x50958e
  509583:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  509586:	5f                   	pop    edi
  509587:	5e                   	pop    esi
  509588:	83 c4 08             	add    esp,0x8
  50958b:	c2 04 00             	ret    0x4
  50958e:	5f                   	pop    edi
  50958f:	33 c0                	xor    eax,eax
  509591:	5e                   	pop    esi
  509592:	83 c4 08             	add    esp,0x8
  509595:	c2 04 00             	ret    0x4
  509598:	cc                   	int3
  509599:	cc                   	int3
  50959a:	cc                   	int3
  50959b:	cc                   	int3
  50959c:	cc                   	int3
  50959d:	cc                   	int3
  50959e:	cc                   	int3
  50959f:	cc                   	int3
  5095a0:	83 ec 08             	sub    esp,0x8
  5095a3:	53                   	push   ebx
  5095a4:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  5095a8:	55                   	push   ebp
  5095a9:	8b 2b                	mov    ebp,DWORD PTR [ebx]
  5095ab:	56                   	push   esi
  5095ac:	57                   	push   edi
  5095ad:	8b f9                	mov    edi,ecx
  5095af:	8b b7 a0 03 00 00    	mov    esi,DWORD PTR [edi+0x3a0]
  5095b5:	8b 87 9c 03 00 00    	mov    eax,DWORD PTR [edi+0x39c]
  5095bb:	6a 00                	push   0x0
  5095bd:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  5095c1:	51                   	push   ecx
  5095c2:	56                   	push   esi
  5095c3:	50                   	push   eax
  5095c4:	8d 54 24 2c          	lea    edx,[esp+0x2c]
  5095c8:	52                   	push   edx
  5095c9:	89 6c 24 24          	mov    DWORD PTR [esp+0x24],ebp
  5095cd:	89 5c 24 28          	mov    DWORD PTR [esp+0x28],ebx
  5095d1:	e8 ea ee ff ff       	call   0x5084c0
  5095d6:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  5095da:	83 c4 14             	add    esp,0x14
  5095dd:	3b c6                	cmp    eax,esi
  5095df:	74 2b                	je     0x50960c
  5095e1:	39 28                	cmp    DWORD PTR [eax],ebp
  5095e3:	75 27                	jne    0x50960c
  5095e5:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  5095e8:	74 11                	je     0x5095fb
  5095ea:	83 c0 08             	add    eax,0x8
  5095ed:	3b c6                	cmp    eax,esi
  5095ef:	75 f0                	jne    0x5095e1
  5095f1:	5f                   	pop    edi
  5095f2:	5e                   	pop    esi
  5095f3:	5d                   	pop    ebp
  5095f4:	5b                   	pop    ebx
  5095f5:	83 c4 08             	add    esp,0x8
  5095f8:	c2 04 00             	ret    0x4
  5095fb:	50                   	push   eax
  5095fc:	8d 44 24 20          	lea    eax,[esp+0x20]
  509600:	50                   	push   eax
  509601:	8d 8f 98 03 00 00    	lea    ecx,[edi+0x398]
  509607:	e8 f4 fc ff ff       	call   0x509300
  50960c:	5f                   	pop    edi
  50960d:	5e                   	pop    esi
  50960e:	5d                   	pop    ebp
  50960f:	5b                   	pop    ebx
  509610:	83 c4 08             	add    esp,0x8
  509613:	c2 04 00             	ret    0x4
  509616:	cc                   	int3
  509617:	cc                   	int3
  509618:	cc                   	int3
  509619:	cc                   	int3
  50961a:	cc                   	int3
  50961b:	cc                   	int3
  50961c:	cc                   	int3
  50961d:	cc                   	int3
  50961e:	cc                   	int3
  50961f:	cc                   	int3
  509620:	56                   	push   esi
  509621:	57                   	push   edi
  509622:	8b f9                	mov    edi,ecx
  509624:	8b 37                	mov    esi,DWORD PTR [edi]
  509626:	3b f7                	cmp    esi,edi
  509628:	74 26                	je     0x509650
  50962a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  509630:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  509633:	8b 06                	mov    eax,DWORD PTR [esi]
  509635:	89 01                	mov    DWORD PTR [ecx],eax
  509637:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50963a:	8b ce                	mov    ecx,esi
  50963c:	e8 cf ec ff ff       	call   0x508310
  509641:	56                   	push   esi
  509642:	e8 b9 94 14 00       	call   0x652b00
  509647:	8b 37                	mov    esi,DWORD PTR [edi]
  509649:	83 c4 04             	add    esp,0x4
  50964c:	3b f7                	cmp    esi,edi
  50964e:	75 e0                	jne    0x509630
  509650:	5f                   	pop    edi
  509651:	5e                   	pop    esi
  509652:	c3                   	ret
  509653:	cc                   	int3
  509654:	cc                   	int3
  509655:	cc                   	int3
  509656:	cc                   	int3
  509657:	cc                   	int3
  509658:	cc                   	int3
  509659:	cc                   	int3
  50965a:	cc                   	int3
  50965b:	cc                   	int3
  50965c:	cc                   	int3
  50965d:	cc                   	int3
  50965e:	cc                   	int3
  50965f:	cc                   	int3
  509660:	57                   	push   edi
  509661:	8b f9                	mov    edi,ecx
  509663:	8b 07                	mov    eax,DWORD PTR [edi]
  509665:	3b c7                	cmp    eax,edi
  509667:	74 2f                	je     0x509698
  509669:	56                   	push   esi
  50966a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  509670:	8b 08                	mov    ecx,DWORD PTR [eax]
  509672:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  509675:	8d 70 fc             	lea    esi,[eax-0x4]
  509678:	85 f6                	test   esi,esi
  50967a:	89 0a                	mov    DWORD PTR [edx],ecx
  50967c:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50967f:	74 10                	je     0x509691
  509681:	8b ce                	mov    ecx,esi
  509683:	e8 28 ed ff ff       	call   0x5083b0
  509688:	56                   	push   esi
  509689:	e8 72 94 14 00       	call   0x652b00
  50968e:	83 c4 04             	add    esp,0x4
  509691:	8b 07                	mov    eax,DWORD PTR [edi]
  509693:	3b c7                	cmp    eax,edi
  509695:	75 d9                	jne    0x509670
  509697:	5e                   	pop    esi
  509698:	5f                   	pop    edi
  509699:	c3                   	ret
  50969a:	cc                   	int3
  50969b:	cc                   	int3
  50969c:	cc                   	int3
  50969d:	cc                   	int3
  50969e:	cc                   	int3
  50969f:	cc                   	int3
  5096a0:	56                   	push   esi
  5096a1:	57                   	push   edi
  5096a2:	8b f9                	mov    edi,ecx
  5096a4:	8b 37                	mov    esi,DWORD PTR [edi]
  5096a6:	3b f7                	cmp    esi,edi
  5096a8:	74 26                	je     0x5096d0
  5096aa:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  5096b0:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  5096b3:	8b 06                	mov    eax,DWORD PTR [esi]
  5096b5:	89 01                	mov    DWORD PTR [ecx],eax
  5096b7:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  5096ba:	8b ce                	mov    ecx,esi
  5096bc:	e8 ff ec ff ff       	call   0x5083c0
  5096c1:	56                   	push   esi
  5096c2:	e8 39 94 14 00       	call   0x652b00
  5096c7:	8b 37                	mov    esi,DWORD PTR [edi]
  5096c9:	83 c4 04             	add    esp,0x4
  5096cc:	3b f7                	cmp    esi,edi
  5096ce:	75 e0                	jne    0x5096b0
  5096d0:	5f                   	pop    edi
  5096d1:	5e                   	pop    esi
  5096d2:	c3                   	ret
  5096d3:	cc                   	int3
  5096d4:	cc                   	int3
  5096d5:	cc                   	int3
  5096d6:	cc                   	int3
  5096d7:	cc                   	int3
  5096d8:	cc                   	int3
  5096d9:	cc                   	int3
  5096da:	cc                   	int3
  5096db:	cc                   	int3
  5096dc:	cc                   	int3
  5096dd:	cc                   	int3
  5096de:	cc                   	int3
  5096df:	cc                   	int3
  5096e0:	56                   	push   esi
  5096e1:	8b f1                	mov    esi,ecx
  5096e3:	e8 d8 fd ff ff       	call   0x5094c0
  5096e8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  5096ed:	74 0f                	je     0x5096fe
  5096ef:	a1 68 60 91 00       	mov    eax,ds:0x916068
  5096f4:	56                   	push   esi
  5096f5:	50                   	push   eax
  5096f6:	e8 a5 a5 f5 ff       	call   0x463ca0
  5096fb:	83 c4 08             	add    esp,0x8
  5096fe:	8b c6                	mov    eax,esi
  509700:	5e                   	pop    esi
  509701:	c2 04 00             	ret    0x4
  509704:	cc                   	int3
  509705:	cc                   	int3
  509706:	cc                   	int3
  509707:	cc                   	int3
  509708:	cc                   	int3
  509709:	cc                   	int3
  50970a:	cc                   	int3
  50970b:	cc                   	int3
  50970c:	cc                   	int3
  50970d:	cc                   	int3
  50970e:	cc                   	int3
  50970f:	cc                   	int3
  509710:	55                   	push   ebp
  509711:	8b ec                	mov    ebp,esp
  509713:	83 e4 f0             	and    esp,0xfffffff0
  509716:	83 ec 14             	sub    esp,0x14
  509719:	53                   	push   ebx
  50971a:	56                   	push   esi
  50971b:	57                   	push   edi
  50971c:	8b f9                	mov    edi,ecx
  50971e:	81 3f 00 04 00 00    	cmp    DWORD PTR [edi],0x400
  509724:	89 7c 24 18          	mov    DWORD PTR [esp+0x18],edi
  509728:	0f 85 cb 00 00 00    	jne    0x5097f9
  50972e:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  509731:	8b 88 8c 00 00 00    	mov    ecx,DWORD PTR [eax+0x8c]
  509737:	8b 51 18             	mov    edx,DWORD PTR [ecx+0x18]
  50973a:	c1 ea 12             	shr    edx,0x12
  50973d:	f6 c2 01             	test   dl,0x1
  509740:	0f 84 b3 00 00 00    	je     0x5097f9
  509746:	8b b7 78 03 00 00    	mov    esi,DWORD PTR [edi+0x378]
  50974c:	32 db                	xor    bl,bl
  50974e:	8b ff                	mov    edi,edi
  509750:	8d 87 78 03 00 00    	lea    eax,[edi+0x378]
  509756:	3b f0                	cmp    esi,eax
  509758:	74 61                	je     0x5097bb
  50975a:	66 83 7e 1c 00       	cmp    WORD PTR [esi+0x1c],0x0
  50975f:	8b 06                	mov    eax,DWORD PTR [esi]
  509761:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  509765:	74 4a                	je     0x5097b1
  509767:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50976a:	8d 4e 08             	lea    ecx,[esi+0x8]
  50976d:	33 d2                	xor    edx,edx
  50976f:	3b c1                	cmp    eax,ecx
  509771:	74 3e                	je     0x5097b1
  509773:	0f b7 78 1c          	movzx  edi,WORD PTR [eax+0x1c]
  509777:	8b 00                	mov    eax,DWORD PTR [eax]
  509779:	03 d7                	add    edx,edi
  50977b:	3b c1                	cmp    eax,ecx
  50977d:	75 f4                	jne    0x509773
  50977f:	85 d2                	test   edx,edx
  509781:	74 2a                	je     0x5097ad
  509783:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  509786:	a9 00 00 00 08       	test   eax,0x8000000
  50978b:	76 20                	jbe    0x5097ad
  50978d:	a9 00 00 04 04       	test   eax,0x4040000
  509792:	75 19                	jne    0x5097ad
  509794:	8b ce                	mov    ecx,esi
  509796:	b3 01                	mov    bl,0x1
  509798:	e8 23 fd ff ff       	call   0x5094c0
  50979d:	8b 0d 68 60 91 00    	mov    ecx,DWORD PTR ds:0x916068
  5097a3:	56                   	push   esi
  5097a4:	51                   	push   ecx
  5097a5:	e8 f6 a4 f5 ff       	call   0x463ca0
  5097aa:	83 c4 08             	add    esp,0x8
  5097ad:	8b 7c 24 18          	mov    edi,DWORD PTR [esp+0x18]
  5097b1:	84 db                	test   bl,bl
  5097b3:	8b 74 24 1c          	mov    esi,DWORD PTR [esp+0x1c]
  5097b7:	74 97                	je     0x509750
  5097b9:	eb 3e                	jmp    0x5097f9
  5097bb:	84 db                	test   bl,bl
  5097bd:	75 3a                	jne    0x5097f9
  5097bf:	8b 30                	mov    esi,DWORD PTR [eax]
  5097c1:	8d 87 78 03 00 00    	lea    eax,[edi+0x378]
  5097c7:	3b f0                	cmp    esi,eax
  5097c9:	74 2e                	je     0x5097f9
  5097cb:	f7 46 18 00 00 04 00 	test   DWORD PTR [esi+0x18],0x40000
  5097d2:	8b 3e                	mov    edi,DWORD PTR [esi]
  5097d4:	75 19                	jne    0x5097ef
  5097d6:	8b ce                	mov    ecx,esi
  5097d8:	b3 01                	mov    bl,0x1
  5097da:	e8 e1 fc ff ff       	call   0x5094c0
  5097df:	8b 15 68 60 91 00    	mov    edx,DWORD PTR ds:0x916068
  5097e5:	56                   	push   esi
  5097e6:	52                   	push   edx
  5097e7:	e8 b4 a4 f5 ff       	call   0x463ca0
  5097ec:	83 c4 08             	add    esp,0x8
  5097ef:	84 db                	test   bl,bl
  5097f1:	8b f7                	mov    esi,edi
  5097f3:	8b 7c 24 18          	mov    edi,DWORD PTR [esp+0x18]
  5097f7:	74 c8                	je     0x5097c1
  5097f9:	a1 60 60 91 00       	mov    eax,ds:0x916060
  5097fe:	50                   	push   eax
  5097ff:	e8 3c cb f5 ff       	call   0x466340
  509804:	33 c9                	xor    ecx,ecx
  509806:	83 c4 04             	add    esp,0x4
  509809:	3b c1                	cmp    eax,ecx
  50980b:	0f 84 7f 00 00 00    	je     0x509890
  509811:	8b 75 08             	mov    esi,DWORD PTR [ebp+0x8]
  509814:	89 48 10             	mov    DWORD PTR [eax+0x10],ecx
  509817:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  50981a:	89 48 18             	mov    DWORD PTR [eax+0x18],ecx
  50981d:	89 48 20             	mov    DWORD PTR [eax+0x20],ecx
  509820:	89 48 30             	mov    DWORD PTR [eax+0x30],ecx
  509823:	89 48 34             	mov    DWORD PTR [eax+0x34],ecx
  509826:	89 48 38             	mov    DWORD PTR [eax+0x38],ecx
  509829:	89 48 40             	mov    DWORD PTR [eax+0x40],ecx
  50982c:	89 08                	mov    DWORD PTR [eax],ecx
  50982e:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  509831:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  509834:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  509837:	89 48 58             	mov    DWORD PTR [eax+0x58],ecx
  50983a:	89 48 54             	mov    DWORD PTR [eax+0x54],ecx
  50983d:	89 48 50             	mov    DWORD PTR [eax+0x50],ecx
  509840:	89 48 5c             	mov    DWORD PTR [eax+0x5c],ecx
  509843:	89 48 60             	mov    DWORD PTR [eax+0x60],ecx
  509846:	89 48 64             	mov    DWORD PTR [eax+0x64],ecx
  509849:	66 89 48 68          	mov    WORD PTR [eax+0x68],cx
  50984d:	66 89 48 6a          	mov    WORD PTR [eax+0x6a],cx
  509851:	66 89 48 6c          	mov    WORD PTR [eax+0x6c],cx
  509855:	88 48 6e             	mov    BYTE PTR [eax+0x6e],cl
  509858:	88 48 6f             	mov    BYTE PTR [eax+0x6f],cl
  50985b:	8b 4e 18             	mov    ecx,DWORD PTR [esi+0x18]
  50985e:	81 e1 00 00 ff ff    	and    ecx,0xffff0000
  509864:	89 48 5c             	mov    DWORD PTR [eax+0x5c],ecx
  509867:	8b 96 84 00 00 00    	mov    edx,DWORD PTR [esi+0x84]
  50986d:	8d 8e 80 00 00 00    	lea    ecx,[esi+0x80]
  509873:	89 02                	mov    DWORD PTR [edx],eax
  509875:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  509878:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  50987b:	89 08                	mov    DWORD PTR [eax],ecx
  50987d:	0f b7 4e 1e          	movzx  ecx,WORD PTR [esi+0x1e]
  509881:	ff 07                	inc    DWORD PTR [edi]
  509883:	ff 44 8f 04          	inc    DWORD PTR [edi+ecx*4+0x4]
  509887:	5f                   	pop    edi
  509888:	5e                   	pop    esi
  509889:	5b                   	pop    ebx
  50988a:	8b e5                	mov    esp,ebp
  50988c:	5d                   	pop    ebp
  50988d:	c2 04 00             	ret    0x4
  509890:	5f                   	pop    edi
  509891:	5e                   	pop    esi
  509892:	33 c0                	xor    eax,eax
  509894:	5b                   	pop    ebx
  509895:	8b e5                	mov    esp,ebp
  509897:	5d                   	pop    ebp
  509898:	c2 04 00             	ret    0x4
  50989b:	cc                   	int3
  50989c:	cc                   	int3
  50989d:	cc                   	int3
  50989e:	cc                   	int3
  50989f:	cc                   	int3
  5098a0:	53                   	push   ebx
  5098a1:	55                   	push   ebp
  5098a2:	56                   	push   esi
  5098a3:	8b e9                	mov    ebp,ecx
  5098a5:	8b 85 78 03 00 00    	mov    eax,DWORD PTR [ebp+0x378]
  5098ab:	8d b5 78 03 00 00    	lea    esi,[ebp+0x378]
  5098b1:	33 db                	xor    ebx,ebx
  5098b3:	3b c6                	cmp    eax,esi
  5098b5:	57                   	push   edi
  5098b6:	74 20                	je     0x5098d8
  5098b8:	8b 3e                	mov    edi,DWORD PTR [esi]
  5098ba:	3b fb                	cmp    edi,ebx
  5098bc:	74 16                	je     0x5098d4
  5098be:	8b cf                	mov    ecx,edi
  5098c0:	e8 fb fb ff ff       	call   0x5094c0
  5098c5:	a1 68 60 91 00       	mov    eax,ds:0x916068
  5098ca:	57                   	push   edi
  5098cb:	50                   	push   eax
  5098cc:	e8 cf a3 f5 ff       	call   0x463ca0
  5098d1:	83 c4 08             	add    esp,0x8
  5098d4:	39 36                	cmp    DWORD PTR [esi],esi
  5098d6:	75 e0                	jne    0x5098b8
  5098d8:	8b 85 64 03 00 00    	mov    eax,DWORD PTR [ebp+0x364]
  5098de:	8b 30                	mov    esi,DWORD PTR [eax]
  5098e0:	3b f0                	cmp    esi,eax
  5098e2:	74 68                	je     0x50994c
  5098e4:	8b 7e 10             	mov    edi,DWORD PTR [esi+0x10]
  5098e7:	3b fb                	cmp    edi,ebx
  5098e9:	74 18                	je     0x509903
  5098eb:	8b cf                	mov    ecx,edi
  5098ed:	e8 3e 58 ff ff       	call   0x4ff130
  5098f2:	53                   	push   ebx
  5098f3:	68 a0 00 00 00       	push   0xa0
  5098f8:	57                   	push   edi
  5098f9:	b9 30 5b 92 00       	mov    ecx,0x925b30
  5098fe:	e8 6d 6a 0c 00       	call   0x5d0370
  509903:	38 5e 15             	cmp    BYTE PTR [esi+0x15],bl
  509906:	75 3c                	jne    0x509944
  509908:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50990b:	38 58 15             	cmp    BYTE PTR [eax+0x15],bl
  50990e:	75 1b                	jne    0x50992b
  509910:	8b f0                	mov    esi,eax
  509912:	8b 06                	mov    eax,DWORD PTR [esi]
  509914:	38 58 15             	cmp    BYTE PTR [eax+0x15],bl
  509917:	75 2b                	jne    0x509944
  509919:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  509920:	8b f0                	mov    esi,eax
  509922:	8b 06                	mov    eax,DWORD PTR [esi]
  509924:	38 58 15             	cmp    BYTE PTR [eax+0x15],bl
  509927:	74 f7                	je     0x509920
  509929:	eb 19                	jmp    0x509944
  50992b:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50992e:	38 58 15             	cmp    BYTE PTR [eax+0x15],bl
  509931:	75 0f                	jne    0x509942
  509933:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  509936:	75 0a                	jne    0x509942
  509938:	8b f0                	mov    esi,eax
  50993a:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50993d:	38 58 15             	cmp    BYTE PTR [eax+0x15],bl
  509940:	74 f1                	je     0x509933
  509942:	8b f0                	mov    esi,eax
  509944:	3b b5 64 03 00 00    	cmp    esi,DWORD PTR [ebp+0x364]
  50994a:	75 98                	jne    0x5098e4
  50994c:	8b 8d 64 03 00 00    	mov    ecx,DWORD PTR [ebp+0x364]
  509952:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  509955:	8d b5 60 03 00 00    	lea    esi,[ebp+0x360]
  50995b:	52                   	push   edx
  50995c:	8b ce                	mov    ecx,esi
  50995e:	e8 fd ab ff ff       	call   0x504560
  509963:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  509966:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  509969:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50996c:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  50996f:	89 00                	mov    DWORD PTR [eax],eax
  509971:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  509974:	89 76 08             	mov    DWORD PTR [esi+0x8],esi
  509977:	a1 60 60 91 00       	mov    eax,ds:0x916060
  50997c:	50                   	push   eax
  50997d:	e8 ae c9 f5 ff       	call   0x466330
  509982:	8b 0d 64 60 91 00    	mov    ecx,DWORD PTR ds:0x916064
  509988:	51                   	push   ecx
  509989:	89 1d 60 60 91 00    	mov    DWORD PTR ds:0x916060,ebx
  50998f:	e8 9c c9 f5 ff       	call   0x466330
  509994:	8b 15 68 60 91 00    	mov    edx,DWORD PTR ds:0x916068
  50999a:	52                   	push   edx
  50999b:	89 1d 64 60 91 00    	mov    DWORD PTR ds:0x916064,ebx
  5099a1:	e8 8a c9 f5 ff       	call   0x466330
  5099a6:	83 c4 0c             	add    esp,0xc
  5099a9:	5f                   	pop    edi
  5099aa:	5e                   	pop    esi
  5099ab:	5d                   	pop    ebp
  5099ac:	89 1d 68 60 91 00    	mov    DWORD PTR ds:0x916068,ebx
  5099b2:	5b                   	pop    ebx
  5099b3:	c3                   	ret
  5099b4:	cc                   	int3
  5099b5:	cc                   	int3
  5099b6:	cc                   	int3
  5099b7:	cc                   	int3
  5099b8:	cc                   	int3
  5099b9:	cc                   	int3
  5099ba:	cc                   	int3
  5099bb:	cc                   	int3
  5099bc:	cc                   	int3
  5099bd:	cc                   	int3
  5099be:	cc                   	int3
  5099bf:	cc                   	int3
  5099c0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  5099c4:	8b 08                	mov    ecx,DWORD PTR [eax]
  5099c6:	81 f9 00 bb 03 00    	cmp    ecx,0x3bb00
  5099cc:	56                   	push   esi
  5099cd:	57                   	push   edi
  5099ce:	75 42                	jne    0x509a12
  5099d0:	83 c0 17             	add    eax,0x17
  5099d3:	83 e0 f0             	and    eax,0xfffffff0
  5099d6:	8d 70 10             	lea    esi,[eax+0x10]
  5099d9:	8b 40 0c             	mov    eax,DWORD PTR [eax+0xc]
  5099dc:	85 c0                	test   eax,eax
  5099de:	74 2a                	je     0x509a0a
  5099e0:	8b f8                	mov    edi,eax
  5099e2:	56                   	push   esi
  5099e3:	b9 38 6a 91 00       	mov    ecx,0x916a38
  5099e8:	e8 b3 39 f5 ff       	call   0x45d3a0
  5099ed:	85 c0                	test   eax,eax
  5099ef:	74 10                	je     0x509a01
  5099f1:	ff 0d 50 6a 91 00    	dec    DWORD PTR ds:0x916a50
  5099f7:	8b 06                	mov    eax,DWORD PTR [esi]
  5099f9:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  5099fc:	89 01                	mov    DWORD PTR [ecx],eax
  5099fe:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  509a01:	81 c6 80 00 00 00    	add    esi,0x80
  509a07:	4f                   	dec    edi
  509a08:	75 d8                	jne    0x5099e2
  509a0a:	5f                   	pop    edi
  509a0b:	b8 01 00 00 00       	mov    eax,0x1
  509a10:	5e                   	pop    esi
  509a11:	c3                   	ret
  509a12:	81 f9 00 bc 03 00    	cmp    ecx,0x3bc00
  509a18:	0f 85 a8 00 00 00    	jne    0x509ac6
  509a1e:	55                   	push   ebp
  509a1f:	8d 68 17             	lea    ebp,[eax+0x17]
  509a22:	83 e5 f0             	and    ebp,0xfffffff0
  509a25:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  509a28:	33 f6                	xor    esi,esi
  509a2a:	85 c0                	test   eax,eax
  509a2c:	0f 8e 8b 00 00 00    	jle    0x509abd
  509a32:	53                   	push   ebx
  509a33:	85 f6                	test   esi,esi
  509a35:	8d 45 10             	lea    eax,[ebp+0x10]
  509a38:	75 04                	jne    0x509a3e
  509a3a:	8b f8                	mov    edi,eax
  509a3c:	eb 1d                	jmp    0x509a5b
  509a3e:	33 d2                	xor    edx,edx
  509a40:	85 f6                	test   esi,esi
  509a42:	7e 15                	jle    0x509a59
  509a44:	0f b7 48 0a          	movzx  ecx,WORD PTR [eax+0xa]
  509a48:	8d 0c 49             	lea    ecx,[ecx+ecx*2]
  509a4b:	42                   	inc    edx
  509a4c:	c1 e1 04             	shl    ecx,0x4
  509a4f:	3b d6                	cmp    edx,esi
  509a51:	8d 44 08 50          	lea    eax,[eax+ecx*1+0x50]
  509a55:	74 e3                	je     0x509a3a
  509a57:	7c eb                	jl     0x509a44
  509a59:	33 ff                	xor    edi,edi
  509a5b:	8b 5f 0c             	mov    ebx,DWORD PTR [edi+0xc]
  509a5e:	85 db                	test   ebx,ebx
  509a60:	74 17                	je     0x509a79
  509a62:	8b cb                	mov    ecx,ebx
  509a64:	e8 57 fa ff ff       	call   0x5094c0
  509a69:	8b 15 68 60 91 00    	mov    edx,DWORD PTR ds:0x916068
  509a6f:	53                   	push   ebx
  509a70:	52                   	push   edx
  509a71:	e8 2a a2 f5 ff       	call   0x463ca0
  509a76:	83 c4 08             	add    esp,0x8
  509a79:	8b 0d 40 6a 91 00    	mov    ecx,DWORD PTR ds:0x916a40
  509a7f:	81 f9 40 6a 91 00    	cmp    ecx,0x916a40
  509a85:	74 1e                	je     0x509aa5
  509a87:	39 79 08             	cmp    DWORD PTR [ecx+0x8],edi
  509a8a:	8b 01                	mov    eax,DWORD PTR [ecx]
  509a8c:	75 0e                	jne    0x509a9c
  509a8e:	8b 49 04             	mov    ecx,DWORD PTR [ecx+0x4]
  509a91:	89 01                	mov    DWORD PTR [ecx],eax
  509a93:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  509a96:	ff 0d 48 6a 91 00    	dec    DWORD PTR ds:0x916a48
  509a9c:	3d 40 6a 91 00       	cmp    eax,0x916a40
  509aa1:	8b c8                	mov    ecx,eax
  509aa3:	75 e2                	jne    0x509a87
  509aa5:	57                   	push   edi
  509aa6:	b9 c0 66 91 00       	mov    ecx,0x9166c0
  509aab:	e8 f0 fa ff ff       	call   0x5095a0
  509ab0:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  509ab3:	46                   	inc    esi
  509ab4:	3b f0                	cmp    esi,eax
  509ab6:	0f 8c 77 ff ff ff    	jl     0x509a33
  509abc:	5b                   	pop    ebx
  509abd:	5d                   	pop    ebp
  509abe:	5f                   	pop    edi
  509abf:	b8 01 00 00 00       	mov    eax,0x1
  509ac4:	5e                   	pop    esi
  509ac5:	c3                   	ret
  509ac6:	5f                   	pop    edi
  509ac7:	33 c0                	xor    eax,eax
  509ac9:	5e                   	pop    esi
  509aca:	c3                   	ret
  509acb:	cc                   	int3
  509acc:	cc                   	int3
  509acd:	cc                   	int3
  509ace:	cc                   	int3
  509acf:	cc                   	int3
  509ad0:	53                   	push   ebx
  509ad1:	8d 99 78 03 00 00    	lea    ebx,[ecx+0x378]
  509ad7:	56                   	push   esi
  509ad8:	8b 33                	mov    esi,DWORD PTR [ebx]
  509ada:	3b f3                	cmp    esi,ebx
  509adc:	74 34                	je     0x509b12
  509ade:	55                   	push   ebp
  509adf:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  509ae3:	57                   	push   edi
  509ae4:	85 6e 18             	test   DWORD PTR [esi+0x18],ebp
  509ae7:	8b 3e                	mov    edi,DWORD PTR [esi]
  509ae9:	76 1f                	jbe    0x509b0a
  509aeb:	6a 01                	push   0x1
  509aed:	8b ce                	mov    ecx,esi
  509aef:	e8 ac f0 ff ff       	call   0x508ba0
  509af4:	8b ce                	mov    ecx,esi
  509af6:	e8 c5 f9 ff ff       	call   0x5094c0
  509afb:	a1 68 60 91 00       	mov    eax,ds:0x916068
  509b00:	56                   	push   esi
  509b01:	50                   	push   eax
  509b02:	e8 99 a1 f5 ff       	call   0x463ca0
  509b07:	83 c4 08             	add    esp,0x8
  509b0a:	3b fb                	cmp    edi,ebx
  509b0c:	8b f7                	mov    esi,edi
  509b0e:	75 d4                	jne    0x509ae4
  509b10:	5f                   	pop    edi
  509b11:	5d                   	pop    ebp
  509b12:	5e                   	pop    esi
  509b13:	5b                   	pop    ebx
  509b14:	c2 04 00             	ret    0x4
  509b17:	cc                   	int3
  509b18:	cc                   	int3
  509b19:	cc                   	int3
  509b1a:	cc                   	int3
  509b1b:	cc                   	int3
  509b1c:	cc                   	int3
  509b1d:	cc                   	int3
  509b1e:	cc                   	int3
  509b1f:	cc                   	int3
  509b20:	68 00 00 00 f7       	push   0xf7000000
  509b25:	b9 c0 66 91 00       	mov    ecx,0x9166c0
  509b2a:	e8 a1 ff ff ff       	call   0x509ad0
  509b2f:	c3                   	ret
  509b30:	55                   	push   ebp
  509b31:	8b ec                	mov    ebp,esp
  509b33:	83 e4 f0             	and    esp,0xfffffff0
  509b36:	81 ec 44 01 00 00    	sub    esp,0x144
  509b3c:	d9 45 0c             	fld    DWORD PTR [ebp+0xc]
  509b3f:	a0 6c 60 91 00       	mov    al,ds:0x91606c
  509b44:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509b4a:	53                   	push   ebx
  509b4b:	88 44 24 24          	mov    BYTE PTR [esp+0x24],al
  509b4f:	56                   	push   esi
  509b50:	57                   	push   edi
  509b51:	df e0                	fnstsw ax
  509b53:	8b f9                	mov    edi,ecx
  509b55:	f6 c4 41             	test   ah,0x41
  509b58:	0f 8b 80 0a 00 00    	jnp    0x50a5de
  509b5e:	d9 45 0c             	fld    DWORD PTR [ebp+0xc]
  509b61:	d8 5f 74             	fcomp  DWORD PTR [edi+0x74]
  509b64:	df e0                	fnstsw ax
  509b66:	f6 c4 41             	test   ah,0x41
  509b69:	0f 84 6f 0a 00 00    	je     0x50a5de
  509b6f:	d9 45 0c             	fld    DWORD PTR [ebp+0xc]
  509b72:	d8 5f 70             	fcomp  DWORD PTR [edi+0x70]
  509b75:	df e0                	fnstsw ax
  509b77:	f6 c4 05             	test   ah,0x5
  509b7a:	0f 8b 5e 0a 00 00    	jnp    0x50a5de
  509b80:	8b 4f 14             	mov    ecx,DWORD PTR [edi+0x14]
  509b83:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  509b87:	8b 4f 7c             	mov    ecx,DWORD PTR [edi+0x7c]
  509b8a:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  509b8d:	8b 90 ec 00 00 00    	mov    edx,DWORD PTR [eax+0xec]
  509b93:	d9 80 a4 00 00 00    	fld    DWORD PTR [eax+0xa4]
  509b99:	89 54 24 4c          	mov    DWORD PTR [esp+0x4c],edx
  509b9d:	d8 0d d4 9d 89 00    	fmul   DWORD PTR ds:0x899dd4
  509ba3:	8b 90 bc 00 00 00    	mov    edx,DWORD PTR [eax+0xbc]
  509ba9:	89 54 24 48          	mov    DWORD PTR [esp+0x48],edx
  509bad:	8b 90 f0 00 00 00    	mov    edx,DWORD PTR [eax+0xf0]
  509bb3:	d9 54 24 70          	fst    DWORD PTR [esp+0x70]
  509bb7:	89 54 24 44          	mov    DWORD PTR [esp+0x44],edx
  509bbb:	d8 0d 68 10 89 00    	fmul   DWORD PTR ds:0x891068
  509bc1:	8b 90 00 01 00 00    	mov    edx,DWORD PTR [eax+0x100]
  509bc7:	89 54 24 54          	mov    DWORD PTR [esp+0x54],edx
  509bcb:	8b 90 fc 00 00 00    	mov    edx,DWORD PTR [eax+0xfc]
  509bd1:	d9 9c 24 28 01 00 00 	fstp   DWORD PTR [esp+0x128]
  509bd8:	89 94 24 f4 00 00 00 	mov    DWORD PTR [esp+0xf4],edx
  509bdf:	d9 45 0c             	fld    DWORD PTR [ebp+0xc]
  509be2:	8b 90 0c 01 00 00    	mov    edx,DWORD PTR [eax+0x10c]
  509be8:	d8 88 c4 00 00 00    	fmul   DWORD PTR [eax+0xc4]
  509bee:	89 94 24 08 01 00 00 	mov    DWORD PTR [esp+0x108],edx
  509bf5:	d9 80 c0 00 00 00    	fld    DWORD PTR [eax+0xc0]
  509bfb:	8b 90 cc 00 00 00    	mov    edx,DWORD PTR [eax+0xcc]
  509c01:	d9 80 04 01 00 00    	fld    DWORD PTR [eax+0x104]
  509c07:	89 54 24 1c          	mov    DWORD PTR [esp+0x1c],edx
  509c0b:	d9 80 e8 00 00 00    	fld    DWORD PTR [eax+0xe8]
  509c11:	8b 90 d8 00 00 00    	mov    edx,DWORD PTR [eax+0xd8]
  509c17:	d9 80 b8 00 00 00    	fld    DWORD PTR [eax+0xb8]
  509c1d:	89 54 24 20          	mov    DWORD PTR [esp+0x20],edx
  509c21:	8b 90 d0 00 00 00    	mov    edx,DWORD PTR [eax+0xd0]
  509c27:	89 54 24 50          	mov    DWORD PTR [esp+0x50],edx
  509c2b:	8b 10                	mov    edx,DWORD PTR [eax]
  509c2d:	89 94 24 c0 00 00 00 	mov    DWORD PTR [esp+0xc0],edx
  509c34:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  509c37:	89 94 24 c4 00 00 00 	mov    DWORD PTR [esp+0xc4],edx
  509c3e:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  509c41:	8b 40 0c             	mov    eax,DWORD PTR [eax+0xc]
  509c44:	89 94 24 c8 00 00 00 	mov    DWORD PTR [esp+0xc8],edx
  509c4b:	89 84 24 cc 00 00 00 	mov    DWORD PTR [esp+0xcc],eax
  509c52:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  509c55:	8d 50 30             	lea    edx,[eax+0x30]
  509c58:	8b 32                	mov    esi,DWORD PTR [edx]
  509c5a:	8b 5a 04             	mov    ebx,DWORD PTR [edx+0x4]
  509c5d:	89 9c 24 80 00 00 00 	mov    DWORD PTR [esp+0x80],ebx
  509c64:	8b 5a 08             	mov    ebx,DWORD PTR [edx+0x8]
  509c67:	8b 52 0c             	mov    edx,DWORD PTR [edx+0xc]
  509c6a:	89 94 24 88 00 00 00 	mov    DWORD PTR [esp+0x88],edx
  509c71:	89 9c 24 84 00 00 00 	mov    DWORD PTR [esp+0x84],ebx
  509c78:	8d 50 70             	lea    edx,[eax+0x70]
  509c7b:	8b 1a                	mov    ebx,DWORD PTR [edx]
  509c7d:	89 9c 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],ebx
  509c84:	8b 5a 04             	mov    ebx,DWORD PTR [edx+0x4]
  509c87:	89 9c 24 d4 00 00 00 	mov    DWORD PTR [esp+0xd4],ebx
  509c8e:	8b 5a 08             	mov    ebx,DWORD PTR [edx+0x8]
  509c91:	8b 52 0c             	mov    edx,DWORD PTR [edx+0xc]
  509c94:	89 94 24 dc 00 00 00 	mov    DWORD PTR [esp+0xdc],edx
  509c9b:	89 9c 24 d8 00 00 00 	mov    DWORD PTR [esp+0xd8],ebx
  509ca2:	8d 50 10             	lea    edx,[eax+0x10]
  509ca5:	8b 1a                	mov    ebx,DWORD PTR [edx]
  509ca7:	89 5c 24 5c          	mov    DWORD PTR [esp+0x5c],ebx
  509cab:	8b 5a 04             	mov    ebx,DWORD PTR [edx+0x4]
  509cae:	89 5c 24 60          	mov    DWORD PTR [esp+0x60],ebx
  509cb2:	8b 5a 08             	mov    ebx,DWORD PTR [edx+0x8]
  509cb5:	8b 52 0c             	mov    edx,DWORD PTR [edx+0xc]
  509cb8:	89 54 24 68          	mov    DWORD PTR [esp+0x68],edx
  509cbc:	89 5c 24 64          	mov    DWORD PTR [esp+0x64],ebx
  509cc0:	8d 90 80 00 00 00    	lea    edx,[eax+0x80]
  509cc6:	8b 1a                	mov    ebx,DWORD PTR [edx]
  509cc8:	89 9c 24 30 01 00 00 	mov    DWORD PTR [esp+0x130],ebx
  509ccf:	8b 5a 04             	mov    ebx,DWORD PTR [edx+0x4]
  509cd2:	89 9c 24 34 01 00 00 	mov    DWORD PTR [esp+0x134],ebx
  509cd9:	8b 5a 08             	mov    ebx,DWORD PTR [edx+0x8]
  509cdc:	8b 52 0c             	mov    edx,DWORD PTR [edx+0xc]
  509cdf:	89 94 24 3c 01 00 00 	mov    DWORD PTR [esp+0x13c],edx
  509ce6:	8d 50 60             	lea    edx,[eax+0x60]
  509ce9:	89 9c 24 38 01 00 00 	mov    DWORD PTR [esp+0x138],ebx
  509cf0:	8b 1a                	mov    ebx,DWORD PTR [edx]
  509cf2:	89 74 24 7c          	mov    DWORD PTR [esp+0x7c],esi
  509cf6:	89 9c 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],ebx
  509cfd:	8b 5a 04             	mov    ebx,DWORD PTR [edx+0x4]
  509d00:	89 9c 24 b4 00 00 00 	mov    DWORD PTR [esp+0xb4],ebx
  509d07:	8b 5a 08             	mov    ebx,DWORD PTR [edx+0x8]
  509d0a:	8b 52 0c             	mov    edx,DWORD PTR [edx+0xc]
  509d0d:	89 94 24 bc 00 00 00 	mov    DWORD PTR [esp+0xbc],edx
  509d14:	8b 90 e0 00 00 00    	mov    edx,DWORD PTR [eax+0xe0]
  509d1a:	85 d2                	test   edx,edx
  509d1c:	8b d0                	mov    edx,eax
  509d1e:	8a 80 14 01 00 00    	mov    al,BYTE PTR [eax+0x114]
  509d24:	89 9c 24 b8 00 00 00 	mov    DWORD PTR [esp+0xb8],ebx
  509d2b:	8b 9a dc 00 00 00    	mov    ebx,DWORD PTR [edx+0xdc]
  509d31:	89 9c 24 f8 00 00 00 	mov    DWORD PTR [esp+0xf8],ebx
  509d38:	8d 59 60             	lea    ebx,[ecx+0x60]
  509d3b:	0f 95 44 24 2d       	setne  BYTE PTR [esp+0x2d]
  509d40:	83 c1 20             	add    ecx,0x20
  509d43:	89 9c 24 0c 01 00 00 	mov    DWORD PTR [esp+0x10c],ebx
  509d4a:	8b 9a 90 00 00 00    	mov    ebx,DWORD PTR [edx+0x90]
  509d50:	85 db                	test   ebx,ebx
  509d52:	89 8c 24 f0 00 00 00 	mov    DWORD PTR [esp+0xf0],ecx
  509d59:	8a 8a 95 00 00 00    	mov    cl,BYTE PTR [edx+0x95]
  509d5f:	0f 95 44 24 27       	setne  BYTE PTR [esp+0x27]
  509d64:	84 c9                	test   cl,cl
  509d66:	88 44 24 2f          	mov    BYTE PTR [esp+0x2f],al
  509d6a:	8a 47 18             	mov    al,BYTE PTR [edi+0x18]
  509d6d:	0f 95 44 24 26       	setne  BYTE PTR [esp+0x26]
  509d72:	a8 01                	test   al,0x1
  509d74:	89 94 24 00 01 00 00 	mov    DWORD PTR [esp+0x100],edx
  509d7b:	75 0d                	jne    0x509d8a
  509d7d:	f7 47 18 00 00 40 00 	test   DWORD PTR [edi+0x18],0x400000
  509d84:	75 04                	jne    0x509d8a
  509d86:	32 d2                	xor    dl,dl
  509d88:	eb 02                	jmp    0x509d8c
  509d8a:	b2 01                	mov    dl,0x1
  509d8c:	d8 15 68 09 89 00    	fcom   DWORD PTR ds:0x890968
  509d92:	df e0                	fnstsw ax
  509d94:	f6 c4 41             	test   ah,0x41
  509d97:	74 33                	je     0x509dcc
  509d99:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509d9f:	df e0                	fnstsw ax
  509da1:	f6 c4 05             	test   ah,0x5
  509da4:	7b 28                	jnp    0x509dce
  509da6:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  509daa:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509db0:	df e0                	fnstsw ax
  509db2:	f6 c4 41             	test   ah,0x41
  509db5:	74 17                	je     0x509dce
  509db7:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  509dbb:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509dc1:	df e0                	fnstsw ax
  509dc3:	f6 c4 05             	test   ah,0x5
  509dc6:	7b 06                	jnp    0x509dce
  509dc8:	32 c9                	xor    cl,cl
  509dca:	eb 04                	jmp    0x509dd0
  509dcc:	dd d8                	fstp   st(0)
  509dce:	b1 01                	mov    cl,0x1
  509dd0:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  509dd4:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509dda:	df e0                	fnstsw ax
  509ddc:	f6 c4 41             	test   ah,0x41
  509ddf:	74 37                	je     0x509e18
  509de1:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  509de5:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509deb:	df e0                	fnstsw ax
  509ded:	f6 c4 05             	test   ah,0x5
  509df0:	7b 26                	jnp    0x509e18
  509df2:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  509df6:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509dfc:	df e0                	fnstsw ax
  509dfe:	f6 c4 41             	test   ah,0x41
  509e01:	74 15                	je     0x509e18
  509e03:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  509e07:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509e0d:	df e0                	fnstsw ax
  509e0f:	f6 c4 05             	test   ah,0x5
  509e12:	7b 04                	jnp    0x509e18
  509e14:	32 c0                	xor    al,al
  509e16:	eb 02                	jmp    0x509e1a
  509e18:	b0 01                	mov    al,0x1
  509e1a:	84 c0                	test   al,al
  509e1c:	d8 4c 24 48          	fmul   DWORD PTR [esp+0x48]
  509e20:	d9 9c 24 8c 00 00 00 	fstp   DWORD PTR [esp+0x8c]
  509e27:	d8 4c 24 4c          	fmul   DWORD PTR [esp+0x4c]
  509e2b:	d9 5c 24 74          	fstp   DWORD PTR [esp+0x74]
  509e2f:	d9 44 24 54          	fld    DWORD PTR [esp+0x54]
  509e33:	d8 4c 24 44          	fmul   DWORD PTR [esp+0x44]
  509e37:	d9 5c 24 54          	fstp   DWORD PTR [esp+0x54]
  509e3b:	d8 c9                	fmul   st,st(1)
  509e3d:	de e9                	fsubp  st(1),st
  509e3f:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  509e43:	d8 a4 24 8c 00 00 00 	fsub   DWORD PTR [esp+0x8c]
  509e4a:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  509e4e:	d9 44 24 4c          	fld    DWORD PTR [esp+0x4c]
  509e52:	d8 64 24 74          	fsub   DWORD PTR [esp+0x74]
  509e56:	d9 5c 24 4c          	fstp   DWORD PTR [esp+0x4c]
  509e5a:	d9 44 24 44          	fld    DWORD PTR [esp+0x44]
  509e5e:	d8 64 24 54          	fsub   DWORD PTR [esp+0x54]
  509e62:	d9 5c 24 44          	fstp   DWORD PTR [esp+0x44]
  509e66:	74 12                	je     0x509e7a
  509e68:	84 c9                	test   cl,cl
  509e6a:	75 12                	jne    0x509e7e
  509e6c:	84 d2                	test   dl,dl
  509e6e:	74 12                	je     0x509e82
  509e70:	84 c9                	test   cl,cl
  509e72:	75 0e                	jne    0x509e82
  509e74:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  509e78:	eb 0b                	jmp    0x509e85
  509e7a:	84 c9                	test   cl,cl
  509e7c:	74 ee                	je     0x509e6c
  509e7e:	84 d2                	test   dl,dl
  509e80:	75 ee                	jne    0x509e70
  509e82:	d9 45 08             	fld    DWORD PTR [ebp+0x8]
  509e85:	de c9                	fmulp  st(1),st
  509e87:	d9 c0                	fld    st(0)
  509e89:	e8 f2 ac 2b 00       	call   0x7c4b80
  509e8e:	8b c8                	mov    ecx,eax
  509e90:	85 c9                	test   ecx,ecx
  509e92:	75 23                	jne    0x509eb7
  509e94:	d8 47 10             	fadd   DWORD PTR [edi+0x10]
  509e97:	d8 15 6c 09 89 00    	fcom   DWORD PTR ds:0x89096c
  509e9d:	d9 57 10             	fst    DWORD PTR [edi+0x10]
  509ea0:	df e0                	fnstsw ax
  509ea2:	f6 c4 41             	test   ah,0x41
  509ea5:	75 10                	jne    0x509eb7
  509ea7:	d8 25 6c 09 89 00    	fsub   DWORD PTR ds:0x89096c
  509ead:	b9 01 00 00 00       	mov    ecx,0x1
  509eb2:	d9 5f 10             	fstp   DWORD PTR [edi+0x10]
  509eb5:	eb 02                	jmp    0x509eb9
  509eb7:	dd d8                	fstp   st(0)
  509eb9:	85 c9                	test   ecx,ecx
  509ebb:	0f 8e 16 07 00 00    	jle    0x50a5d7
  509ec1:	d9 84 24 b0 00 00 00 	fld    DWORD PTR [esp+0xb0]
  509ec8:	89 4c 24 6c          	mov    DWORD PTR [esp+0x6c],ecx
  509ecc:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  509ed2:	d9 9c 24 fc 00 00 00 	fstp   DWORD PTR [esp+0xfc]
  509ed9:	d9 84 24 b4 00 00 00 	fld    DWORD PTR [esp+0xb4]
  509ee0:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  509ee6:	d9 9c 24 2c 01 00 00 	fstp   DWORD PTR [esp+0x12c]
  509eed:	d9 84 24 b8 00 00 00 	fld    DWORD PTR [esp+0xb8]
  509ef4:	d8 0d d4 33 89 00    	fmul   DWORD PTR ds:0x8933d4
  509efa:	d9 9c 24 04 01 00 00 	fstp   DWORD PTR [esp+0x104]
  509f01:	eb 04                	jmp    0x509f07
  509f03:	8b 74 24 7c          	mov    esi,DWORD PTR [esp+0x7c]
  509f07:	8b 54 24 54          	mov    edx,DWORD PTR [esp+0x54]
  509f0b:	8b 9c 24 80 00 00 00 	mov    ebx,DWORD PTR [esp+0x80]
  509f12:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  509f16:	51                   	push   ecx
  509f17:	52                   	push   edx
  509f18:	c7 44 24 38 00 00 00 	mov    DWORD PTR [esp+0x38],0x0
  509f1f:	00 
  509f20:	c7 44 24 3c 00 00 00 	mov    DWORD PTR [esp+0x3c],0x0
  509f27:	00 
  509f28:	c7 44 24 40 00 00 00 	mov    DWORD PTR [esp+0x40],0x0
  509f2f:	00 
  509f30:	c7 84 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],0x0
  509f37:	00 00 00 00 
  509f3b:	c7 84 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],0x0
  509f42:	00 00 00 00 
  509f46:	c7 84 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],0x0
  509f4d:	00 00 00 00 
  509f51:	e8 8a 3a f5 ff       	call   0x45d9e0
  509f56:	d8 44 24 4c          	fadd   DWORD PTR [esp+0x4c]
  509f5a:	83 c4 08             	add    esp,0x8
  509f5d:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  509f61:	d9 44 24 44          	fld    DWORD PTR [esp+0x44]
  509f65:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509f6b:	df e0                	fnstsw ax
  509f6d:	f6 c4 41             	test   ah,0x41
  509f70:	0f 84 77 02 00 00    	je     0x50a1ed
  509f76:	d9 44 24 44          	fld    DWORD PTR [esp+0x44]
  509f7a:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  509f80:	df e0                	fnstsw ax
  509f82:	f6 c4 05             	test   ah,0x5
  509f85:	0f 8b 62 02 00 00    	jnp    0x50a1ed
  509f8b:	8a 44 24 2f          	mov    al,BYTE PTR [esp+0x2f]
  509f8f:	84 c0                	test   al,al
  509f91:	0f 84 dc 00 00 00    	je     0x50a073
  509f97:	8b 8c 24 84 00 00 00 	mov    ecx,DWORD PTR [esp+0x84]
  509f9e:	8d 44 24 18          	lea    eax,[esp+0x18]
  509fa2:	50                   	push   eax
  509fa3:	51                   	push   ecx
  509fa4:	e8 37 3a f5 ff       	call   0x45d9e0
  509fa9:	d9 5c 24 24          	fstp   DWORD PTR [esp+0x24]
  509fad:	8d 54 24 20          	lea    edx,[esp+0x20]
  509fb1:	52                   	push   edx
  509fb2:	53                   	push   ebx
  509fb3:	e8 28 3a f5 ff       	call   0x45d9e0
  509fb8:	d9 5c 24 68          	fstp   DWORD PTR [esp+0x68]
  509fbc:	8d 44 24 28          	lea    eax,[esp+0x28]
  509fc0:	50                   	push   eax
  509fc1:	56                   	push   esi
  509fc2:	e8 19 3a f5 ff       	call   0x45d9e0
  509fc7:	d9 9c 24 58 01 00 00 	fstp   DWORD PTR [esp+0x158]
  509fce:	8b 54 24 7c          	mov    edx,DWORD PTR [esp+0x7c]
  509fd2:	8d 4c 24 30          	lea    ecx,[esp+0x30]
  509fd6:	51                   	push   ecx
  509fd7:	52                   	push   edx
  509fd8:	e8 03 3a f5 ff       	call   0x45d9e0
  509fdd:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  509fe1:	8b 8c 24 80 00 00 00 	mov    ecx,DWORD PTR [esp+0x80]
  509fe8:	8d 44 24 38          	lea    eax,[esp+0x38]
  509fec:	50                   	push   eax
  509fed:	51                   	push   ecx
  509fee:	e8 ed 39 f5 ff       	call   0x45d9e0
  509ff3:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  509ff7:	8b 84 24 84 00 00 00 	mov    eax,DWORD PTR [esp+0x84]
  509ffe:	8d 54 24 40          	lea    edx,[esp+0x40]
  50a002:	52                   	push   edx
  50a003:	50                   	push   eax
  50a004:	e8 d7 39 f5 ff       	call   0x45d9e0
  50a009:	d9 84 24 70 01 00 00 	fld    DWORD PTR [esp+0x170]
  50a010:	d8 84 24 f0 00 00 00 	fadd   DWORD PTR [esp+0xf0]
  50a017:	83 c4 30             	add    esp,0x30
  50a01a:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  50a01e:	d9 44 24 58          	fld    DWORD PTR [esp+0x58]
  50a022:	d8 84 24 c4 00 00 00 	fadd   DWORD PTR [esp+0xc4]
  50a029:	d9 5c 24 34          	fstp   DWORD PTR [esp+0x34]
  50a02d:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  50a031:	d8 84 24 c8 00 00 00 	fadd   DWORD PTR [esp+0xc8]
  50a038:	d9 5c 24 38          	fstp   DWORD PTR [esp+0x38]
  50a03c:	d8 84 24 d0 00 00 00 	fadd   DWORD PTR [esp+0xd0]
  50a043:	d9 9c 24 90 00 00 00 	fstp   DWORD PTR [esp+0x90]
  50a04a:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  50a04e:	d8 84 24 d4 00 00 00 	fadd   DWORD PTR [esp+0xd4]
  50a055:	d9 9c 24 94 00 00 00 	fstp   DWORD PTR [esp+0x94]
  50a05c:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  50a060:	d8 84 24 d8 00 00 00 	fadd   DWORD PTR [esp+0xd8]
  50a067:	d9 9c 24 98 00 00 00 	fstp   DWORD PTR [esp+0x98]
  50a06e:	e9 f0 01 00 00       	jmp    0x50a263
  50a073:	8b 94 24 84 00 00 00 	mov    edx,DWORD PTR [esp+0x84]
  50a07a:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50a07e:	51                   	push   ecx
  50a07f:	52                   	push   edx
  50a080:	e8 5b 39 f5 ff       	call   0x45d9e0
  50a085:	dc c0                	fadd   st(0),st
  50a087:	d9 84 24 d0 00 00 00 	fld    DWORD PTR [esp+0xd0]
  50a08e:	8d 44 24 20          	lea    eax,[esp+0x20]
  50a092:	d8 a4 24 8c 00 00 00 	fsub   DWORD PTR [esp+0x8c]
  50a099:	50                   	push   eax
  50a09a:	53                   	push   ebx
  50a09b:	de c1                	faddp  st(1),st
  50a09d:	d9 c0                	fld    st(0)
  50a09f:	d8 4f 40             	fmul   DWORD PTR [edi+0x40]
  50a0a2:	d9 5c 24 40          	fstp   DWORD PTR [esp+0x40]
  50a0a6:	d9 c0                	fld    st(0)
  50a0a8:	d8 4f 44             	fmul   DWORD PTR [edi+0x44]
  50a0ab:	d9 5c 24 44          	fstp   DWORD PTR [esp+0x44]
  50a0af:	d8 4f 48             	fmul   DWORD PTR [edi+0x48]
  50a0b2:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  50a0b6:	e8 25 39 f5 ff       	call   0x45d9e0
  50a0bb:	dc c0                	fadd   st(0),st
  50a0bd:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  50a0c1:	d9 84 24 d4 00 00 00 	fld    DWORD PTR [esp+0xd4]
  50a0c8:	51                   	push   ecx
  50a0c9:	d8 a4 24 94 00 00 00 	fsub   DWORD PTR [esp+0x94]
  50a0d0:	56                   	push   esi
  50a0d1:	de c1                	faddp  st(1),st
  50a0d3:	d9 c0                	fld    st(0)
  50a0d5:	d8 4f 30             	fmul   DWORD PTR [edi+0x30]
  50a0d8:	d9 c1                	fld    st(1)
  50a0da:	d8 4f 34             	fmul   DWORD PTR [edi+0x34]
  50a0dd:	d9 9c 24 2c 01 00 00 	fstp   DWORD PTR [esp+0x12c]
  50a0e4:	d9 c9                	fxch   st(1)
  50a0e6:	d8 4f 38             	fmul   DWORD PTR [edi+0x38]
  50a0e9:	d9 9c 24 30 01 00 00 	fstp   DWORD PTR [esp+0x130]
  50a0f0:	d8 44 24 48          	fadd   DWORD PTR [esp+0x48]
  50a0f4:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  50a0f8:	d9 84 24 2c 01 00 00 	fld    DWORD PTR [esp+0x12c]
  50a0ff:	d8 44 24 4c          	fadd   DWORD PTR [esp+0x4c]
  50a103:	d9 5c 24 4c          	fstp   DWORD PTR [esp+0x4c]
  50a107:	d9 84 24 30 01 00 00 	fld    DWORD PTR [esp+0x130]
  50a10e:	d8 44 24 50          	fadd   DWORD PTR [esp+0x50]
  50a112:	d9 5c 24 50          	fstp   DWORD PTR [esp+0x50]
  50a116:	e8 c5 38 f5 ff       	call   0x45d9e0
  50a11b:	dc c0                	fadd   st(0),st
  50a11d:	8b 44 24 74          	mov    eax,DWORD PTR [esp+0x74]
  50a121:	d9 84 24 d8 00 00 00 	fld    DWORD PTR [esp+0xd8]
  50a128:	8d 54 24 30          	lea    edx,[esp+0x30]
  50a12c:	d8 a4 24 94 00 00 00 	fsub   DWORD PTR [esp+0x94]
  50a133:	52                   	push   edx
  50a134:	50                   	push   eax
  50a135:	de c1                	faddp  st(1),st
  50a137:	d9 c0                	fld    st(0)
  50a139:	d8 4f 20             	fmul   DWORD PTR [edi+0x20]
  50a13c:	d9 c1                	fld    st(1)
  50a13e:	d8 4f 24             	fmul   DWORD PTR [edi+0x24]
  50a141:	d9 9c 24 34 01 00 00 	fstp   DWORD PTR [esp+0x134]
  50a148:	d9 c9                	fxch   st(1)
  50a14a:	d8 4f 28             	fmul   DWORD PTR [edi+0x28]
  50a14d:	d9 9c 24 38 01 00 00 	fstp   DWORD PTR [esp+0x138]
  50a154:	d8 44 24 50          	fadd   DWORD PTR [esp+0x50]
  50a158:	d9 5c 24 50          	fstp   DWORD PTR [esp+0x50]
  50a15c:	d9 84 24 34 01 00 00 	fld    DWORD PTR [esp+0x134]
  50a163:	d8 44 24 54          	fadd   DWORD PTR [esp+0x54]
  50a167:	d9 5c 24 54          	fstp   DWORD PTR [esp+0x54]
  50a16b:	d9 84 24 38 01 00 00 	fld    DWORD PTR [esp+0x138]
  50a172:	d8 44 24 58          	fadd   DWORD PTR [esp+0x58]
  50a176:	d9 5c 24 58          	fstp   DWORD PTR [esp+0x58]
  50a17a:	e8 61 38 f5 ff       	call   0x45d9e0
  50a17f:	8b 94 24 80 00 00 00 	mov    edx,DWORD PTR [esp+0x80]
  50a186:	dc c0                	fadd   st(0),st
  50a188:	d9 84 24 f0 00 00 00 	fld    DWORD PTR [esp+0xf0]
  50a18f:	8d 4c 24 38          	lea    ecx,[esp+0x38]
  50a193:	d8 64 24 7c          	fsub   DWORD PTR [esp+0x7c]
  50a197:	51                   	push   ecx
  50a198:	52                   	push   edx
  50a199:	de c1                	faddp  st(1),st
  50a19b:	d9 9c 24 b8 00 00 00 	fstp   DWORD PTR [esp+0xb8]
  50a1a2:	e8 39 38 f5 ff       	call   0x45d9e0
  50a1a7:	dc c0                	fadd   st(0),st
  50a1a9:	d9 84 24 fc 00 00 00 	fld    DWORD PTR [esp+0xfc]
  50a1b0:	8b 8c 24 8c 00 00 00 	mov    ecx,DWORD PTR [esp+0x8c]
  50a1b7:	d8 a4 24 88 00 00 00 	fsub   DWORD PTR [esp+0x88]
  50a1be:	8d 44 24 40          	lea    eax,[esp+0x40]
  50a1c2:	50                   	push   eax
  50a1c3:	51                   	push   ecx
  50a1c4:	de c1                	faddp  st(1),st
  50a1c6:	d9 9c 24 c4 00 00 00 	fstp   DWORD PTR [esp+0xc4]
  50a1cd:	e8 0e 38 f5 ff       	call   0x45d9e0
  50a1d2:	dc c0                	fadd   st(0),st
  50a1d4:	83 c4 30             	add    esp,0x30
  50a1d7:	d9 84 24 d8 00 00 00 	fld    DWORD PTR [esp+0xd8]
  50a1de:	d8 64 24 64          	fsub   DWORD PTR [esp+0x64]
  50a1e2:	de c1                	faddp  st(1),st
  50a1e4:	d9 9c 24 98 00 00 00 	fstp   DWORD PTR [esp+0x98]
  50a1eb:	eb 76                	jmp    0x50a263
  50a1ed:	8b 84 24 08 01 00 00 	mov    eax,DWORD PTR [esp+0x108]
  50a1f4:	85 c0                	test   eax,eax
  50a1f6:	74 23                	je     0x50a21b
  50a1f8:	8d 54 24 18          	lea    edx,[esp+0x18]
  50a1fc:	52                   	push   edx
  50a1fd:	8d 84 24 ac 00 00 00 	lea    eax,[esp+0xac]
  50a204:	50                   	push   eax
  50a205:	8d 8c 24 80 00 00 00 	lea    ecx,[esp+0x80]
  50a20c:	51                   	push   ecx
  50a20d:	8d 54 24 5c          	lea    edx,[esp+0x5c]
  50a211:	52                   	push   edx
  50a212:	8b cf                	mov    ecx,edi
  50a214:	e8 17 47 ff ff       	call   0x4fe930
  50a219:	eb 21                	jmp    0x50a23c
  50a21b:	8d 44 24 18          	lea    eax,[esp+0x18]
  50a21f:	50                   	push   eax
  50a220:	8d 8c 24 ac 00 00 00 	lea    ecx,[esp+0xac]
  50a227:	51                   	push   ecx
  50a228:	8d 94 24 80 00 00 00 	lea    edx,[esp+0x80]
  50a22f:	52                   	push   edx
  50a230:	8d 44 24 5c          	lea    eax,[esp+0x5c]
  50a234:	50                   	push   eax
  50a235:	8b cf                	mov    ecx,edi
  50a237:	e8 34 48 ff ff       	call   0x4fea70
  50a23c:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  50a240:	d8 4c 24 20          	fmul   DWORD PTR [esp+0x20]
  50a244:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  50a248:	d9 44 24 78          	fld    DWORD PTR [esp+0x78]
  50a24c:	d8 4c 24 20          	fmul   DWORD PTR [esp+0x20]
  50a250:	d9 5c 24 34          	fstp   DWORD PTR [esp+0x34]
  50a254:	d9 84 24 a8 00 00 00 	fld    DWORD PTR [esp+0xa8]
  50a25b:	d8 4c 24 20          	fmul   DWORD PTR [esp+0x20]
  50a25f:	d9 5c 24 38          	fstp   DWORD PTR [esp+0x38]
  50a263:	8b 94 24 b0 00 00 00 	mov    edx,DWORD PTR [esp+0xb0]
  50a26a:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50a26e:	51                   	push   ecx
  50a26f:	52                   	push   edx
  50a270:	e8 6b 37 f5 ff       	call   0x45d9e0
  50a275:	d8 a4 24 04 01 00 00 	fsub   DWORD PTR [esp+0x104]
  50a27c:	8b 8c 24 bc 00 00 00 	mov    ecx,DWORD PTR [esp+0xbc]
  50a283:	8d 44 24 20          	lea    eax,[esp+0x20]
  50a287:	d8 84 24 38 01 00 00 	fadd   DWORD PTR [esp+0x138]
  50a28e:	50                   	push   eax
  50a28f:	51                   	push   ecx
  50a290:	d9 9c 24 f0 00 00 00 	fstp   DWORD PTR [esp+0xf0]
  50a297:	e8 44 37 f5 ff       	call   0x45d9e0
  50a29c:	d8 a4 24 3c 01 00 00 	fsub   DWORD PTR [esp+0x13c]
  50a2a3:	8b 84 24 c8 00 00 00 	mov    eax,DWORD PTR [esp+0xc8]
  50a2aa:	8d 54 24 28          	lea    edx,[esp+0x28]
  50a2ae:	52                   	push   edx
  50a2af:	d8 84 24 48 01 00 00 	fadd   DWORD PTR [esp+0x148]
  50a2b6:	50                   	push   eax
  50a2b7:	d9 9c 24 fc 00 00 00 	fstp   DWORD PTR [esp+0xfc]
  50a2be:	e8 1d 37 f5 ff       	call   0x45d9e0
  50a2c3:	d8 a4 24 1c 01 00 00 	fsub   DWORD PTR [esp+0x11c]
  50a2ca:	8d 8c 24 f8 00 00 00 	lea    ecx,[esp+0xf8]
  50a2d1:	51                   	push   ecx
  50a2d2:	8d 47 20             	lea    eax,[edi+0x20]
  50a2d5:	d8 84 24 54 01 00 00 	fadd   DWORD PTR [esp+0x154]
  50a2dc:	50                   	push   eax
  50a2dd:	8b d1                	mov    edx,ecx
  50a2df:	52                   	push   edx
  50a2e0:	d9 9c 24 0c 01 00 00 	fstp   DWORD PTR [esp+0x10c]
  50a2e7:	c7 84 24 10 01 00 00 	mov    DWORD PTR [esp+0x110],0x3f800000
  50a2ee:	00 00 80 3f 
  50a2f2:	e8 29 36 1b 00       	call   0x6bd920
  50a2f7:	8b 8c 24 b0 00 00 00 	mov    ecx,DWORD PTR [esp+0xb0]
  50a2fe:	8d 44 24 3c          	lea    eax,[esp+0x3c]
  50a302:	50                   	push   eax
  50a303:	51                   	push   ecx
  50a304:	e8 d7 36 f5 ff       	call   0x45d9e0
  50a309:	d8 44 24 74          	fadd   DWORD PTR [esp+0x74]
  50a30d:	8b 84 24 9c 00 00 00 	mov    eax,DWORD PTR [esp+0x9c]
  50a314:	8d 54 24 44          	lea    edx,[esp+0x44]
  50a318:	52                   	push   edx
  50a319:	d9 5c 24 4c          	fstp   DWORD PTR [esp+0x4c]
  50a31d:	50                   	push   eax
  50a31e:	e8 bd 36 f5 ff       	call   0x45d9e0
  50a323:	d8 84 24 5c 01 00 00 	fadd   DWORD PTR [esp+0x15c]
  50a32a:	83 c4 34             	add    esp,0x34
  50a32d:	d9 5c 24 28          	fstp   DWORD PTR [esp+0x28]
  50a331:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  50a337:	d9 44 24 4c          	fld    DWORD PTR [esp+0x4c]
  50a33b:	da e9                	fucompp
  50a33d:	df e0                	fnstsw ax
  50a33f:	f6 c4 44             	test   ah,0x44
  50a342:	7b 7c                	jnp    0x50a3c0
  50a344:	8b 54 24 74          	mov    edx,DWORD PTR [esp+0x74]
  50a348:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50a34c:	51                   	push   ecx
  50a34d:	52                   	push   edx
  50a34e:	e8 8d 36 f5 ff       	call   0x45d9e0
  50a353:	d8 44 24 54          	fadd   DWORD PTR [esp+0x54]
  50a357:	83 c4 08             	add    esp,0x8
  50a35a:	d9 54 24 20          	fst    DWORD PTR [esp+0x20]
  50a35e:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  50a364:	df e0                	fnstsw ax
  50a366:	f6 c4 41             	test   ah,0x41
  50a369:	75 24                	jne    0x50a38f
  50a36b:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  50a36f:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  50a375:	d8 5c 24 20          	fcomp  DWORD PTR [esp+0x20]
  50a379:	df e0                	fnstsw ax
  50a37b:	f6 c4 05             	test   ah,0x5
  50a37e:	7a 15                	jp     0x50a395
  50a380:	dd d8                	fstp   st(0)
  50a382:	c7 84 24 ac 00 00 00 	mov    DWORD PTR [esp+0xac],0x3f800000
  50a389:	00 00 80 3f 
  50a38d:	eb 0d                	jmp    0x50a39c
  50a38f:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  50a395:	d9 9c 24 ac 00 00 00 	fstp   DWORD PTR [esp+0xac]
  50a39c:	8a 44 24 2d          	mov    al,BYTE PTR [esp+0x2d]
  50a3a0:	84 c0                	test   al,al
  50a3a2:	75 1c                	jne    0x50a3c0
  50a3a4:	8b 84 24 ac 00 00 00 	mov    eax,DWORD PTR [esp+0xac]
  50a3ab:	50                   	push   eax
  50a3ac:	8d 4f 60             	lea    ecx,[edi+0x60]
  50a3af:	51                   	push   ecx
  50a3b0:	8d 54 24 38          	lea    edx,[esp+0x38]
  50a3b4:	52                   	push   edx
  50a3b5:	8b c2                	mov    eax,edx
  50a3b7:	50                   	push   eax
  50a3b8:	e8 83 52 f5 ff       	call   0x45f640
  50a3bd:	83 c4 10             	add    esp,0x10
  50a3c0:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  50a3c4:	e8 b7 a7 2b 00       	call   0x7c4b80
  50a3c9:	33 db                	xor    ebx,ebx
  50a3cb:	66 8b d8             	mov    bx,ax
  50a3ce:	81 e3 fe ff 00 00    	and    ebx,0xfffe
  50a3d4:	0f b7 cb             	movzx  ecx,bx
  50a3d7:	89 4c 24 28          	mov    DWORD PTR [esp+0x28],ecx
  50a3db:	db 44 24 28          	fild   DWORD PTR [esp+0x28]
  50a3df:	d8 0d dc 9d 89 00    	fmul   DWORD PTR ds:0x899ddc
  50a3e5:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  50a3eb:	e8 90 a7 2b 00       	call   0x7c4b80
  50a3f0:	88 44 24 2e          	mov    BYTE PTR [esp+0x2e],al
  50a3f4:	8b 84 24 f4 00 00 00 	mov    eax,DWORD PTR [esp+0xf4]
  50a3fb:	85 c0                	test   eax,eax
  50a3fd:	74 0b                	je     0x50a40a
  50a3ff:	33 d2                	xor    edx,edx
  50a401:	8a 54 24 18          	mov    dl,BYTE PTR [esp+0x18]
  50a405:	83 e2 01             	and    edx,0x1
  50a408:	0b da                	or     ebx,edx
  50a40a:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  50a40e:	d8 1d 94 9c 89 00    	fcomp  DWORD PTR ds:0x899c94
  50a414:	df e0                	fnstsw ax
  50a416:	f6 c4 41             	test   ah,0x41
  50a419:	75 08                	jne    0x50a423
  50a41b:	c7 44 24 1c 00 00 70 	mov    DWORD PTR [esp+0x1c],0x42700000
  50a422:	42 
  50a423:	8a 44 24 2c          	mov    al,BYTE PTR [esp+0x2c]
  50a427:	84 c0                	test   al,al
  50a429:	75 10                	jne    0x50a43b
  50a42b:	81 3d c0 66 91 00 00 	cmp    DWORD PTR ds:0x9166c0,0x400
  50a432:	04 00 00 
  50a435:	0f 8d 92 01 00 00    	jge    0x50a5cd
  50a43b:	57                   	push   edi
  50a43c:	b9 c0 66 91 00       	mov    ecx,0x9166c0
  50a441:	e8 ca f2 ff ff       	call   0x509710
  50a446:	8b f0                	mov    esi,eax
  50a448:	85 f6                	test   esi,esi
  50a44a:	0f 84 7d 01 00 00    	je     0x50a5cd
  50a450:	8b 84 24 e0 00 00 00 	mov    eax,DWORD PTR [esp+0xe0]
  50a457:	66 ff 47 1c          	inc    WORD PTR [edi+0x1c]
  50a45b:	89 46 50             	mov    DWORD PTR [esi+0x50],eax
  50a45e:	8b 8c 24 e4 00 00 00 	mov    ecx,DWORD PTR [esp+0xe4]
  50a465:	89 4e 54             	mov    DWORD PTR [esi+0x54],ecx
  50a468:	8b 94 24 e8 00 00 00 	mov    edx,DWORD PTR [esp+0xe8]
  50a46f:	8b 8c 24 90 00 00 00 	mov    ecx,DWORD PTR [esp+0x90]
  50a476:	89 56 58             	mov    DWORD PTR [esi+0x58],edx
  50a479:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  50a47d:	d9 44 24 38          	fld    DWORD PTR [esp+0x38]
  50a481:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  50a485:	8b 94 24 94 00 00 00 	mov    edx,DWORD PTR [esp+0x94]
  50a48c:	d9 c9                	fxch   st(1)
  50a48e:	d9 5e 14             	fstp   DWORD PTR [esi+0x14]
  50a491:	89 46 10             	mov    DWORD PTR [esi+0x10],eax
  50a494:	8b 84 24 98 00 00 00 	mov    eax,DWORD PTR [esp+0x98]
  50a49b:	d9 5e 18             	fstp   DWORD PTR [esi+0x18]
  50a49e:	89 4e 30             	mov    DWORD PTR [esi+0x30],ecx
  50a4a1:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  50a4a5:	89 56 34             	mov    DWORD PTR [esi+0x34],edx
  50a4a8:	d8 0d 60 87 89 00    	fmul   DWORD PTR ds:0x898760
  50a4ae:	89 46 38             	mov    DWORD PTR [esi+0x38],eax
  50a4b1:	e8 ca a6 2b 00       	call   0x7c4b80
  50a4b6:	8a 4c 24 2e          	mov    cl,BYTE PTR [esp+0x2e]
  50a4ba:	8d 54 24 18          	lea    edx,[esp+0x18]
  50a4be:	66 89 46 68          	mov    WORD PTR [esi+0x68],ax
  50a4c2:	8b 84 24 f8 00 00 00 	mov    eax,DWORD PTR [esp+0xf8]
  50a4c9:	52                   	push   edx
  50a4ca:	50                   	push   eax
  50a4cb:	88 4e 6e             	mov    BYTE PTR [esi+0x6e],cl
  50a4ce:	66 89 5e 6a          	mov    WORD PTR [esi+0x6a],bx
  50a4d2:	e8 09 35 f5 ff       	call   0x45d9e0
  50a4d7:	d9 54 24 24          	fst    DWORD PTR [esp+0x24]
  50a4db:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  50a4e1:	83 c4 08             	add    esp,0x8
  50a4e4:	df e0                	fnstsw ax
  50a4e6:	f6 c4 41             	test   ah,0x41
  50a4e9:	0f 85 f8 00 00 00    	jne    0x50a5e7
  50a4ef:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  50a4f3:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  50a4f9:	d8 5c 24 1c          	fcomp  DWORD PTR [esp+0x1c]
  50a4fd:	df e0                	fnstsw ax
  50a4ff:	f6 c4 05             	test   ah,0x5
  50a502:	7a 08                	jp     0x50a50c
  50a504:	dd d8                	fstp   st(0)
  50a506:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  50a50c:	d8 0d d8 9d 89 00    	fmul   DWORD PTR ds:0x899dd8
  50a512:	e8 69 a6 2b 00       	call   0x7c4b80
  50a517:	88 46 6f             	mov    BYTE PTR [esi+0x6f],al
  50a51a:	8a 44 24 27          	mov    al,BYTE PTR [esp+0x27]
  50a51e:	84 c0                	test   al,al
  50a520:	c7 44 24 20 00 00 00 	mov    DWORD PTR [esp+0x20],0x0
  50a527:	00 
  50a528:	c7 44 24 58 ff ff ff 	mov    DWORD PTR [esp+0x58],0xffffffff
  50a52f:	ff 
  50a530:	74 75                	je     0x50a5a7
  50a532:	8b 9c 24 00 01 00 00 	mov    ebx,DWORD PTR [esp+0x100]
  50a539:	8b 83 90 00 00 00    	mov    eax,DWORD PTR [ebx+0x90]
  50a53f:	8b c8                	mov    ecx,eax
  50a541:	0f af c8             	imul   ecx,eax
  50a544:	8a 44 24 26          	mov    al,BYTE PTR [esp+0x26]
  50a548:	84 c0                	test   al,al
  50a54a:	89 4c 24 28          	mov    DWORD PTR [esp+0x28],ecx
  50a54e:	db 44 24 28          	fild   DWORD PTR [esp+0x28]
  50a552:	d8 25 6c 09 89 00    	fsub   DWORD PTR ds:0x89096c
  50a558:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  50a55c:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  50a562:	74 0f                	je     0x50a573
  50a564:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  50a568:	dd d8                	fstp   st(0)
  50a56a:	52                   	push   edx
  50a56b:	e8 00 35 f5 ff       	call   0x45da70
  50a570:	83 c4 04             	add    esp,0x4
  50a573:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  50a577:	d8 f9                	fdivr  st,st(1)
  50a579:	d8 0d 64 88 89 00    	fmul   DWORD PTR ds:0x898864
  50a57f:	e8 fc a5 2b 00       	call   0x7c4b80
  50a584:	66 89 46 6c          	mov    WORD PTR [esi+0x6c],ax
  50a588:	8d 44 24 58          	lea    eax,[esp+0x58]
  50a58c:	50                   	push   eax
  50a58d:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  50a591:	51                   	push   ecx
  50a592:	e8 e9 a5 2b 00       	call   0x7c4b80
  50a597:	8b 93 90 00 00 00    	mov    edx,DWORD PTR [ebx+0x90]
  50a59d:	50                   	push   eax
  50a59e:	52                   	push   edx
  50a59f:	e8 1c 46 ff ff       	call   0x4febc0
  50a5a4:	83 c4 10             	add    esp,0x10
  50a5a7:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  50a5ab:	8b 94 24 f0 00 00 00 	mov    edx,DWORD PTR [esp+0xf0]
  50a5b2:	8b 4c 24 58          	mov    ecx,DWORD PTR [esp+0x58]
  50a5b6:	56                   	push   esi
  50a5b7:	89 46 60             	mov    DWORD PTR [esi+0x60],eax
  50a5ba:	8b 84 24 10 01 00 00 	mov    eax,DWORD PTR [esp+0x110]
  50a5c1:	52                   	push   edx
  50a5c2:	89 4e 64             	mov    DWORD PTR [esi+0x64],ecx
  50a5c5:	50                   	push   eax
  50a5c6:	8b cf                	mov    ecx,edi
  50a5c8:	e8 d3 41 ff ff       	call   0x4fe7a0
  50a5cd:	ff 4c 24 6c          	dec    DWORD PTR [esp+0x6c]
  50a5d1:	0f 85 2c f9 ff ff    	jne    0x509f03
  50a5d7:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  50a5db:	89 4f 14             	mov    DWORD PTR [edi+0x14],ecx
  50a5de:	5f                   	pop    edi
  50a5df:	5e                   	pop    esi
  50a5e0:	5b                   	pop    ebx
  50a5e1:	8b e5                	mov    esp,ebp
  50a5e3:	5d                   	pop    ebp
  50a5e4:	c2 08 00             	ret    0x8
  50a5e7:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  50a5ed:	e9 1a ff ff ff       	jmp    0x50a50c
  50a5f2:	cc                   	int3
  50a5f3:	cc                   	int3
  50a5f4:	cc                   	int3
  50a5f5:	cc                   	int3
  50a5f6:	cc                   	int3
  50a5f7:	cc                   	int3
  50a5f8:	cc                   	int3
  50a5f9:	cc                   	int3
  50a5fa:	cc                   	int3
  50a5fb:	cc                   	int3
  50a5fc:	cc                   	int3
  50a5fd:	cc                   	int3
  50a5fe:	cc                   	int3
  50a5ff:	cc                   	int3
  50a600:	56                   	push   esi
  50a601:	57                   	push   edi
  50a602:	8b f9                	mov    edi,ecx
  50a604:	8b 37                	mov    esi,DWORD PTR [edi]
  50a606:	3b f7                	cmp    esi,edi
  50a608:	74 2c                	je     0x50a636
  50a60a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  50a610:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50a613:	8b 06                	mov    eax,DWORD PTR [esi]
  50a615:	89 01                	mov    DWORD PTR [ecx],eax
  50a617:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50a61a:	8b ce                	mov    ecx,esi
  50a61c:	e8 9f ee ff ff       	call   0x5094c0
  50a621:	a1 68 60 91 00       	mov    eax,ds:0x916068
  50a626:	56                   	push   esi
  50a627:	50                   	push   eax
  50a628:	e8 73 96 f5 ff       	call   0x463ca0
  50a62d:	8b 37                	mov    esi,DWORD PTR [edi]
  50a62f:	83 c4 08             	add    esp,0x8
  50a632:	3b f7                	cmp    esi,edi
  50a634:	75 da                	jne    0x50a610
  50a636:	5f                   	pop    edi
  50a637:	5e                   	pop    esi
  50a638:	c3                   	ret
  50a639:	cc                   	int3
  50a63a:	cc                   	int3
  50a63b:	cc                   	int3
  50a63c:	cc                   	int3
  50a63d:	cc                   	int3
  50a63e:	cc                   	int3
  50a63f:	cc                   	int3
  50a640:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50a646:	6a ff                	push   0xffffffff
  50a648:	68 48 df 86 00       	push   0x86df48
  50a64d:	50                   	push   eax
  50a64e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50a655:	83 ec 44             	sub    esp,0x44
  50a658:	56                   	push   esi
  50a659:	57                   	push   edi
  50a65a:	8b f9                	mov    edi,ecx
  50a65c:	81 7f 08 fe ff ff 1f 	cmp    DWORD PTR [edi+0x8],0x1ffffffe
  50a663:	72 4c                	jb     0x50a6b1
  50a665:	6a 13                	push   0x13
  50a667:	33 f6                	xor    esi,esi
  50a669:	68 50 2b 89 00       	push   0x892b50
  50a66e:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  50a672:	c7 44 24 28 0f 00 00 	mov    DWORD PTR [esp+0x28],0xf
  50a679:	00 
  50a67a:	89 74 24 24          	mov    DWORD PTR [esp+0x24],esi
  50a67e:	c6 44 24 14 00       	mov    BYTE PTR [esp+0x14],0x0
  50a683:	e8 28 5d f2 ff       	call   0x4303b0
  50a688:	8d 44 24 08          	lea    eax,[esp+0x8]
  50a68c:	50                   	push   eax
  50a68d:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  50a691:	89 74 24 58          	mov    DWORD PTR [esp+0x58],esi
  50a695:	e8 b6 86 f2 ff       	call   0x432d50
  50a69a:	68 a8 9c 8c 00       	push   0x8c9ca8
  50a69f:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  50a6a3:	51                   	push   ecx
  50a6a4:	c7 44 24 2c 90 f2 8b 	mov    DWORD PTR [esp+0x2c],0x8bf290
  50a6ab:	00 
  50a6ac:	e8 ff af 2b 00       	call   0x7c56b0
  50a6b1:	8b 54 24 68          	mov    edx,DWORD PTR [esp+0x68]
  50a6b5:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a6b8:	8b 74 24 64          	mov    esi,DWORD PTR [esp+0x64]
  50a6bc:	53                   	push   ebx
  50a6bd:	6a 00                	push   0x0
  50a6bf:	52                   	push   edx
  50a6c0:	50                   	push   eax
  50a6c1:	56                   	push   esi
  50a6c2:	50                   	push   eax
  50a6c3:	8b cf                	mov    ecx,edi
  50a6c5:	e8 66 a1 ff ff       	call   0x504830
  50a6ca:	8b 5f 08             	mov    ebx,DWORD PTR [edi+0x8]
  50a6cd:	8b c8                	mov    ecx,eax
  50a6cf:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a6d2:	43                   	inc    ebx
  50a6d3:	3b f0                	cmp    esi,eax
  50a6d5:	89 4c 24 6c          	mov    DWORD PTR [esp+0x6c],ecx
  50a6d9:	89 5f 08             	mov    DWORD PTR [edi+0x8],ebx
  50a6dc:	75 10                	jne    0x50a6ee
  50a6de:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50a6e1:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a6e4:	89 08                	mov    DWORD PTR [eax],ecx
  50a6e6:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  50a6e9:	89 4a 08             	mov    DWORD PTR [edx+0x8],ecx
  50a6ec:	eb 23                	jmp    0x50a711
  50a6ee:	8a 44 24 64          	mov    al,BYTE PTR [esp+0x64]
  50a6f2:	84 c0                	test   al,al
  50a6f4:	74 0d                	je     0x50a703
  50a6f6:	89 0e                	mov    DWORD PTR [esi],ecx
  50a6f8:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a6fb:	3b 30                	cmp    esi,DWORD PTR [eax]
  50a6fd:	75 12                	jne    0x50a711
  50a6ff:	89 08                	mov    DWORD PTR [eax],ecx
  50a701:	eb 0e                	jmp    0x50a711
  50a703:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  50a706:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a709:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  50a70c:	75 03                	jne    0x50a711
  50a70e:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50a711:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50a714:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  50a718:	8d 41 04             	lea    eax,[ecx+0x4]
  50a71b:	8b f1                	mov    esi,ecx
  50a71d:	b3 01                	mov    bl,0x1
  50a71f:	0f 85 a5 00 00 00    	jne    0x50a7ca
  50a725:	55                   	push   ebp
  50a726:	8b 08                	mov    ecx,DWORD PTR [eax]
  50a728:	8b 69 04             	mov    ebp,DWORD PTR [ecx+0x4]
  50a72b:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  50a72e:	3b ca                	cmp    ecx,edx
  50a730:	75 50                	jne    0x50a782
  50a732:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50a735:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  50a739:	75 18                	jne    0x50a753
  50a73b:	8b 08                	mov    ecx,DWORD PTR [eax]
  50a73d:	88 59 14             	mov    BYTE PTR [ecx+0x14],bl
  50a740:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50a743:	8b 10                	mov    edx,DWORD PTR [eax]
  50a745:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  50a748:	c6 41 14 00          	mov    BYTE PTR [ecx+0x14],0x0
  50a74c:	8b 10                	mov    edx,DWORD PTR [eax]
  50a74e:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  50a751:	eb 61                	jmp    0x50a7b4
  50a753:	3b 71 08             	cmp    esi,DWORD PTR [ecx+0x8]
  50a756:	75 0a                	jne    0x50a762
  50a758:	8b f1                	mov    esi,ecx
  50a75a:	56                   	push   esi
  50a75b:	8b cf                	mov    ecx,edi
  50a75d:	e8 ce 9f ff ff       	call   0x504730
  50a762:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a765:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50a768:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50a76b:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50a76e:	c6 42 14 00          	mov    BYTE PTR [edx+0x14],0x0
  50a772:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a775:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  50a778:	51                   	push   ecx
  50a779:	8b cf                	mov    ecx,edi
  50a77b:	e8 10 a0 ff ff       	call   0x504790
  50a780:	eb 32                	jmp    0x50a7b4
  50a782:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  50a786:	74 b3                	je     0x50a73b
  50a788:	3b 31                	cmp    esi,DWORD PTR [ecx]
  50a78a:	75 0a                	jne    0x50a796
  50a78c:	8b f1                	mov    esi,ecx
  50a78e:	56                   	push   esi
  50a78f:	8b cf                	mov    ecx,edi
  50a791:	e8 fa 9f ff ff       	call   0x504790
  50a796:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a799:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50a79c:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50a79f:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50a7a2:	c6 42 14 00          	mov    BYTE PTR [edx+0x14],0x0
  50a7a6:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a7a9:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  50a7ac:	51                   	push   ecx
  50a7ad:	8b cf                	mov    ecx,edi
  50a7af:	e8 7c 9f ff ff       	call   0x504730
  50a7b4:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  50a7b7:	8a 4a 14             	mov    cl,BYTE PTR [edx+0x14]
  50a7ba:	84 c9                	test   cl,cl
  50a7bc:	8d 46 04             	lea    eax,[esi+0x4]
  50a7bf:	0f 84 61 ff ff ff    	je     0x50a726
  50a7c5:	8b 4c 24 70          	mov    ecx,DWORD PTR [esp+0x70]
  50a7c9:	5d                   	pop    ebp
  50a7ca:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a7cd:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50a7d0:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  50a7d4:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50a7d7:	5b                   	pop    ebx
  50a7d8:	89 08                	mov    DWORD PTR [eax],ecx
  50a7da:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  50a7de:	5f                   	pop    edi
  50a7df:	5e                   	pop    esi
  50a7e0:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50a7e7:	83 c4 50             	add    esp,0x50
  50a7ea:	c2 10 00             	ret    0x10
  50a7ed:	cc                   	int3
  50a7ee:	cc                   	int3
  50a7ef:	cc                   	int3
  50a7f0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50a7f6:	6a ff                	push   0xffffffff
  50a7f8:	68 68 df 86 00       	push   0x86df68
  50a7fd:	50                   	push   eax
  50a7fe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50a805:	83 ec 44             	sub    esp,0x44
  50a808:	56                   	push   esi
  50a809:	57                   	push   edi
  50a80a:	8b f9                	mov    edi,ecx
  50a80c:	81 7f 08 fe ff ff 1f 	cmp    DWORD PTR [edi+0x8],0x1ffffffe
  50a813:	72 4c                	jb     0x50a861
  50a815:	6a 13                	push   0x13
  50a817:	33 f6                	xor    esi,esi
  50a819:	68 50 2b 89 00       	push   0x892b50
  50a81e:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  50a822:	c7 44 24 28 0f 00 00 	mov    DWORD PTR [esp+0x28],0xf
  50a829:	00 
  50a82a:	89 74 24 24          	mov    DWORD PTR [esp+0x24],esi
  50a82e:	c6 44 24 14 00       	mov    BYTE PTR [esp+0x14],0x0
  50a833:	e8 78 5b f2 ff       	call   0x4303b0
  50a838:	8d 44 24 08          	lea    eax,[esp+0x8]
  50a83c:	50                   	push   eax
  50a83d:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  50a841:	89 74 24 58          	mov    DWORD PTR [esp+0x58],esi
  50a845:	e8 06 85 f2 ff       	call   0x432d50
  50a84a:	68 a8 9c 8c 00       	push   0x8c9ca8
  50a84f:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  50a853:	51                   	push   ecx
  50a854:	c7 44 24 2c 90 f2 8b 	mov    DWORD PTR [esp+0x2c],0x8bf290
  50a85b:	00 
  50a85c:	e8 4f ae 2b 00       	call   0x7c56b0
  50a861:	8b 54 24 68          	mov    edx,DWORD PTR [esp+0x68]
  50a865:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a868:	8b 74 24 64          	mov    esi,DWORD PTR [esp+0x64]
  50a86c:	53                   	push   ebx
  50a86d:	6a 00                	push   0x0
  50a86f:	52                   	push   edx
  50a870:	50                   	push   eax
  50a871:	56                   	push   esi
  50a872:	50                   	push   eax
  50a873:	8b cf                	mov    ecx,edi
  50a875:	e8 b6 a0 ff ff       	call   0x504930
  50a87a:	8b 5f 08             	mov    ebx,DWORD PTR [edi+0x8]
  50a87d:	8b c8                	mov    ecx,eax
  50a87f:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a882:	43                   	inc    ebx
  50a883:	3b f0                	cmp    esi,eax
  50a885:	89 4c 24 6c          	mov    DWORD PTR [esp+0x6c],ecx
  50a889:	89 5f 08             	mov    DWORD PTR [edi+0x8],ebx
  50a88c:	75 10                	jne    0x50a89e
  50a88e:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50a891:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a894:	89 08                	mov    DWORD PTR [eax],ecx
  50a896:	8b 57 04             	mov    edx,DWORD PTR [edi+0x4]
  50a899:	89 4a 08             	mov    DWORD PTR [edx+0x8],ecx
  50a89c:	eb 23                	jmp    0x50a8c1
  50a89e:	8a 44 24 64          	mov    al,BYTE PTR [esp+0x64]
  50a8a2:	84 c0                	test   al,al
  50a8a4:	74 0d                	je     0x50a8b3
  50a8a6:	89 0e                	mov    DWORD PTR [esi],ecx
  50a8a8:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a8ab:	3b 30                	cmp    esi,DWORD PTR [eax]
  50a8ad:	75 12                	jne    0x50a8c1
  50a8af:	89 08                	mov    DWORD PTR [eax],ecx
  50a8b1:	eb 0e                	jmp    0x50a8c1
  50a8b3:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  50a8b6:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a8b9:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  50a8bc:	75 03                	jne    0x50a8c1
  50a8be:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50a8c1:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50a8c4:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  50a8c8:	8d 41 04             	lea    eax,[ecx+0x4]
  50a8cb:	8b f1                	mov    esi,ecx
  50a8cd:	b3 01                	mov    bl,0x1
  50a8cf:	0f 85 a5 00 00 00    	jne    0x50a97a
  50a8d5:	55                   	push   ebp
  50a8d6:	8b 08                	mov    ecx,DWORD PTR [eax]
  50a8d8:	8b 69 04             	mov    ebp,DWORD PTR [ecx+0x4]
  50a8db:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  50a8de:	3b ca                	cmp    ecx,edx
  50a8e0:	75 50                	jne    0x50a932
  50a8e2:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50a8e5:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  50a8e9:	75 18                	jne    0x50a903
  50a8eb:	8b 08                	mov    ecx,DWORD PTR [eax]
  50a8ed:	88 59 14             	mov    BYTE PTR [ecx+0x14],bl
  50a8f0:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50a8f3:	8b 10                	mov    edx,DWORD PTR [eax]
  50a8f5:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  50a8f8:	c6 41 14 00          	mov    BYTE PTR [ecx+0x14],0x0
  50a8fc:	8b 10                	mov    edx,DWORD PTR [eax]
  50a8fe:	8b 72 04             	mov    esi,DWORD PTR [edx+0x4]
  50a901:	eb 61                	jmp    0x50a964
  50a903:	3b 71 08             	cmp    esi,DWORD PTR [ecx+0x8]
  50a906:	75 0a                	jne    0x50a912
  50a908:	8b f1                	mov    esi,ecx
  50a90a:	56                   	push   esi
  50a90b:	8b cf                	mov    ecx,edi
  50a90d:	e8 7e 9f ff ff       	call   0x504890
  50a912:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a915:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50a918:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50a91b:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50a91e:	c6 42 14 00          	mov    BYTE PTR [edx+0x14],0x0
  50a922:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a925:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  50a928:	51                   	push   ecx
  50a929:	8b cf                	mov    ecx,edi
  50a92b:	e8 b0 5a ff ff       	call   0x5003e0
  50a930:	eb 32                	jmp    0x50a964
  50a932:	80 7a 14 00          	cmp    BYTE PTR [edx+0x14],0x0
  50a936:	74 b3                	je     0x50a8eb
  50a938:	3b 31                	cmp    esi,DWORD PTR [ecx]
  50a93a:	75 0a                	jne    0x50a946
  50a93c:	8b f1                	mov    esi,ecx
  50a93e:	56                   	push   esi
  50a93f:	8b cf                	mov    ecx,edi
  50a941:	e8 9a 5a ff ff       	call   0x5003e0
  50a946:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a949:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50a94c:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50a94f:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50a952:	c6 42 14 00          	mov    BYTE PTR [edx+0x14],0x0
  50a956:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50a959:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  50a95c:	51                   	push   ecx
  50a95d:	8b cf                	mov    ecx,edi
  50a95f:	e8 2c 9f ff ff       	call   0x504890
  50a964:	8b 56 04             	mov    edx,DWORD PTR [esi+0x4]
  50a967:	8a 4a 14             	mov    cl,BYTE PTR [edx+0x14]
  50a96a:	84 c9                	test   cl,cl
  50a96c:	8d 46 04             	lea    eax,[esi+0x4]
  50a96f:	0f 84 61 ff ff ff    	je     0x50a8d6
  50a975:	8b 4c 24 70          	mov    ecx,DWORD PTR [esp+0x70]
  50a979:	5d                   	pop    ebp
  50a97a:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50a97d:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50a980:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  50a984:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50a987:	5b                   	pop    ebx
  50a988:	89 08                	mov    DWORD PTR [eax],ecx
  50a98a:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  50a98e:	5f                   	pop    edi
  50a98f:	5e                   	pop    esi
  50a990:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50a997:	83 c4 50             	add    esp,0x50
  50a99a:	c2 10 00             	ret    0x10
  50a99d:	cc                   	int3
  50a99e:	cc                   	int3
  50a99f:	cc                   	int3
  50a9a0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50a9a6:	6a ff                	push   0xffffffff
  50a9a8:	68 88 df 86 00       	push   0x86df88
  50a9ad:	50                   	push   eax
  50a9ae:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50a9b2:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50a9b9:	83 ec 48             	sub    esp,0x48
  50a9bc:	55                   	push   ebp
  50a9bd:	8b e9                	mov    ebp,ecx
  50a9bf:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50a9c2:	84 c9                	test   cl,cl
  50a9c4:	56                   	push   esi
  50a9c5:	74 4c                	je     0x50aa13
  50a9c7:	6a 1b                	push   0x1b
  50a9c9:	33 f6                	xor    esi,esi
  50a9cb:	68 20 29 89 00       	push   0x892920
  50a9d0:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  50a9d4:	c7 44 24 2c 0f 00 00 	mov    DWORD PTR [esp+0x2c],0xf
  50a9db:	00 
  50a9dc:	89 74 24 28          	mov    DWORD PTR [esp+0x28],esi
  50a9e0:	c6 44 24 18 00       	mov    BYTE PTR [esp+0x18],0x0
  50a9e5:	e8 c6 59 f2 ff       	call   0x4303b0
  50a9ea:	8d 44 24 0c          	lea    eax,[esp+0xc]
  50a9ee:	50                   	push   eax
  50a9ef:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  50a9f3:	89 74 24 5c          	mov    DWORD PTR [esp+0x5c],esi
  50a9f7:	e8 54 83 f2 ff       	call   0x432d50
  50a9fc:	68 78 9f 8c 00       	push   0x8c9f78
  50aa01:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  50aa05:	51                   	push   ecx
  50aa06:	c7 44 24 30 c0 f2 8b 	mov    DWORD PTR [esp+0x30],0x8bf2c0
  50aa0d:	00 
  50aa0e:	e8 9d ac 2b 00       	call   0x7c56b0
  50aa13:	53                   	push   ebx
  50aa14:	8b d8                	mov    ebx,eax
  50aa16:	57                   	push   edi
  50aa17:	8d 4c 24 6c          	lea    ecx,[esp+0x6c]
  50aa1b:	89 5c 24 10          	mov    DWORD PTR [esp+0x10],ebx
  50aa1f:	e8 6c 9f ff ff       	call   0x504990
  50aa24:	8b 03                	mov    eax,DWORD PTR [ebx]
  50aa26:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50aa29:	84 c9                	test   cl,cl
  50aa2b:	74 05                	je     0x50aa32
  50aa2d:	8b 7b 08             	mov    edi,DWORD PTR [ebx+0x8]
  50aa30:	eb 19                	jmp    0x50aa4b
  50aa32:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  50aa35:	8a 4a 15             	mov    cl,BYTE PTR [edx+0x15]
  50aa38:	84 c9                	test   cl,cl
  50aa3a:	74 04                	je     0x50aa40
  50aa3c:	8b f8                	mov    edi,eax
  50aa3e:	eb 0b                	jmp    0x50aa4b
  50aa40:	8b 4c 24 6c          	mov    ecx,DWORD PTR [esp+0x6c]
  50aa44:	3b cb                	cmp    ecx,ebx
  50aa46:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  50aa49:	75 6e                	jne    0x50aab9
  50aa4b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50aa4e:	84 c0                	test   al,al
  50aa50:	8b 73 04             	mov    esi,DWORD PTR [ebx+0x4]
  50aa53:	75 03                	jne    0x50aa58
  50aa55:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  50aa58:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  50aa5b:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  50aa5e:	75 05                	jne    0x50aa65
  50aa60:	89 78 04             	mov    DWORD PTR [eax+0x4],edi
  50aa63:	eb 0b                	jmp    0x50aa70
  50aa65:	39 1e                	cmp    DWORD PTR [esi],ebx
  50aa67:	75 04                	jne    0x50aa6d
  50aa69:	89 3e                	mov    DWORD PTR [esi],edi
  50aa6b:	eb 03                	jmp    0x50aa70
  50aa6d:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50aa70:	8b 5d 04             	mov    ebx,DWORD PTR [ebp+0x4]
  50aa73:	8b 03                	mov    eax,DWORD PTR [ebx]
  50aa75:	3b 44 24 10          	cmp    eax,DWORD PTR [esp+0x10]
  50aa79:	75 16                	jne    0x50aa91
  50aa7b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50aa7e:	84 c0                	test   al,al
  50aa80:	74 04                	je     0x50aa86
  50aa82:	8b c6                	mov    eax,esi
  50aa84:	eb 09                	jmp    0x50aa8f
  50aa86:	57                   	push   edi
  50aa87:	e8 64 5a ff ff       	call   0x5004f0
  50aa8c:	83 c4 04             	add    esp,0x4
  50aa8f:	89 03                	mov    DWORD PTR [ebx],eax
  50aa91:	8b 5d 04             	mov    ebx,DWORD PTR [ebp+0x4]
  50aa94:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  50aa98:	39 4b 08             	cmp    DWORD PTR [ebx+0x8],ecx
  50aa9b:	75 74                	jne    0x50ab11
  50aa9d:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50aaa0:	84 c0                	test   al,al
  50aaa2:	74 07                	je     0x50aaab
  50aaa4:	8b c6                	mov    eax,esi
  50aaa6:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  50aaa9:	eb 66                	jmp    0x50ab11
  50aaab:	57                   	push   edi
  50aaac:	e8 1f 5a ff ff       	call   0x5004d0
  50aab1:	83 c4 04             	add    esp,0x4
  50aab4:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  50aab7:	eb 58                	jmp    0x50ab11
  50aab9:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50aabc:	8b 13                	mov    edx,DWORD PTR [ebx]
  50aabe:	89 11                	mov    DWORD PTR [ecx],edx
  50aac0:	3b 4b 08             	cmp    ecx,DWORD PTR [ebx+0x8]
  50aac3:	75 04                	jne    0x50aac9
  50aac5:	8b f1                	mov    esi,ecx
  50aac7:	eb 1b                	jmp    0x50aae4
  50aac9:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50aacc:	84 c0                	test   al,al
  50aace:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  50aad1:	75 03                	jne    0x50aad6
  50aad3:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  50aad6:	89 3e                	mov    DWORD PTR [esi],edi
  50aad8:	8b 43 08             	mov    eax,DWORD PTR [ebx+0x8]
  50aadb:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  50aade:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  50aae1:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  50aae4:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  50aae7:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  50aaea:	75 05                	jne    0x50aaf1
  50aaec:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50aaef:	eb 0e                	jmp    0x50aaff
  50aaf1:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  50aaf4:	39 18                	cmp    DWORD PTR [eax],ebx
  50aaf6:	75 04                	jne    0x50aafc
  50aaf8:	89 08                	mov    DWORD PTR [eax],ecx
  50aafa:	eb 03                	jmp    0x50aaff
  50aafc:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50aaff:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  50ab02:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50ab05:	8a 53 14             	mov    dl,BYTE PTR [ebx+0x14]
  50ab08:	8a 41 14             	mov    al,BYTE PTR [ecx+0x14]
  50ab0b:	88 51 14             	mov    BYTE PTR [ecx+0x14],dl
  50ab0e:	88 43 14             	mov    BYTE PTR [ebx+0x14],al
  50ab11:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50ab15:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  50ab18:	b3 01                	mov    bl,0x1
  50ab1a:	3a cb                	cmp    cl,bl
  50ab1c:	0f 85 ff 00 00 00    	jne    0x50ac21
  50ab22:	8b 4d 04             	mov    ecx,DWORD PTR [ebp+0x4]
  50ab25:	3b 79 04             	cmp    edi,DWORD PTR [ecx+0x4]
  50ab28:	0f 84 f0 00 00 00    	je     0x50ac1e
  50ab2e:	8b ff                	mov    edi,edi
  50ab30:	38 5f 14             	cmp    BYTE PTR [edi+0x14],bl
  50ab33:	0f 85 e5 00 00 00    	jne    0x50ac1e
  50ab39:	8b 06                	mov    eax,DWORD PTR [esi]
  50ab3b:	3b f8                	cmp    edi,eax
  50ab3d:	75 67                	jne    0x50aba6
  50ab3f:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50ab42:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  50ab45:	84 c9                	test   cl,cl
  50ab47:	75 12                	jne    0x50ab5b
  50ab49:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50ab4c:	56                   	push   esi
  50ab4d:	8b cd                	mov    ecx,ebp
  50ab4f:	c6 46 14 00          	mov    BYTE PTR [esi+0x14],0x0
  50ab53:	e8 d8 9b ff ff       	call   0x504730
  50ab58:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50ab5b:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50ab5e:	84 c9                	test   cl,cl
  50ab60:	75 76                	jne    0x50abd8
  50ab62:	8b 10                	mov    edx,DWORD PTR [eax]
  50ab64:	38 5a 14             	cmp    BYTE PTR [edx+0x14],bl
  50ab67:	75 08                	jne    0x50ab71
  50ab69:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  50ab6c:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50ab6f:	74 63                	je     0x50abd4
  50ab71:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  50ab74:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50ab77:	75 14                	jne    0x50ab8d
  50ab79:	8b 10                	mov    edx,DWORD PTR [eax]
  50ab7b:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50ab7e:	50                   	push   eax
  50ab7f:	8b cd                	mov    ecx,ebp
  50ab81:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  50ab85:	e8 06 9c ff ff       	call   0x504790
  50ab8a:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50ab8d:	8a 4e 14             	mov    cl,BYTE PTR [esi+0x14]
  50ab90:	88 48 14             	mov    BYTE PTR [eax+0x14],cl
  50ab93:	88 5e 14             	mov    BYTE PTR [esi+0x14],bl
  50ab96:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50ab99:	56                   	push   esi
  50ab9a:	8b cd                	mov    ecx,ebp
  50ab9c:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50ab9f:	e8 8c 9b ff ff       	call   0x504730
  50aba4:	eb 78                	jmp    0x50ac1e
  50aba6:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  50aba9:	84 c9                	test   cl,cl
  50abab:	75 11                	jne    0x50abbe
  50abad:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50abb0:	56                   	push   esi
  50abb1:	8b cd                	mov    ecx,ebp
  50abb3:	c6 46 14 00          	mov    BYTE PTR [esi+0x14],0x0
  50abb7:	e8 d4 9b ff ff       	call   0x504790
  50abbc:	8b 06                	mov    eax,DWORD PTR [esi]
  50abbe:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50abc1:	84 c9                	test   cl,cl
  50abc3:	75 13                	jne    0x50abd8
  50abc5:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50abc8:	38 5a 14             	cmp    BYTE PTR [edx+0x14],bl
  50abcb:	75 20                	jne    0x50abed
  50abcd:	8b 08                	mov    ecx,DWORD PTR [eax]
  50abcf:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50abd2:	75 19                	jne    0x50abed
  50abd4:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  50abd8:	8b 55 04             	mov    edx,DWORD PTR [ebp+0x4]
  50abdb:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  50abde:	8b fe                	mov    edi,esi
  50abe0:	3b f8                	cmp    edi,eax
  50abe2:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  50abe5:	0f 85 45 ff ff ff    	jne    0x50ab30
  50abeb:	eb 31                	jmp    0x50ac1e
  50abed:	8b 08                	mov    ecx,DWORD PTR [eax]
  50abef:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50abf2:	75 14                	jne    0x50ac08
  50abf4:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50abf7:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50abfa:	50                   	push   eax
  50abfb:	8b cd                	mov    ecx,ebp
  50abfd:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  50ac01:	e8 2a 9b ff ff       	call   0x504730
  50ac06:	8b 06                	mov    eax,DWORD PTR [esi]
  50ac08:	8a 4e 14             	mov    cl,BYTE PTR [esi+0x14]
  50ac0b:	88 48 14             	mov    BYTE PTR [eax+0x14],cl
  50ac0e:	88 5e 14             	mov    BYTE PTR [esi+0x14],bl
  50ac11:	8b 10                	mov    edx,DWORD PTR [eax]
  50ac13:	56                   	push   esi
  50ac14:	8b cd                	mov    ecx,ebp
  50ac16:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50ac19:	e8 72 9b ff ff       	call   0x504790
  50ac1e:	88 5f 14             	mov    BYTE PTR [edi+0x14],bl
  50ac21:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50ac25:	6a 00                	push   0x0
  50ac27:	6a 18                	push   0x18
  50ac29:	50                   	push   eax
  50ac2a:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50ac2f:	e8 3c 57 0c 00       	call   0x5d0370
  50ac34:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  50ac37:	85 c0                	test   eax,eax
  50ac39:	5f                   	pop    edi
  50ac3a:	5b                   	pop    ebx
  50ac3b:	76 04                	jbe    0x50ac41
  50ac3d:	48                   	dec    eax
  50ac3e:	89 45 08             	mov    DWORD PTR [ebp+0x8],eax
  50ac41:	8b 4c 24 64          	mov    ecx,DWORD PTR [esp+0x64]
  50ac45:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  50ac49:	89 08                	mov    DWORD PTR [eax],ecx
  50ac4b:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  50ac4f:	5e                   	pop    esi
  50ac50:	5d                   	pop    ebp
  50ac51:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50ac58:	83 c4 54             	add    esp,0x54
  50ac5b:	c2 08 00             	ret    0x8
  50ac5e:	cc                   	int3
  50ac5f:	cc                   	int3
  50ac60:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50ac66:	6a ff                	push   0xffffffff
  50ac68:	68 a8 df 86 00       	push   0x86dfa8
  50ac6d:	50                   	push   eax
  50ac6e:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50ac72:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50ac79:	83 ec 48             	sub    esp,0x48
  50ac7c:	55                   	push   ebp
  50ac7d:	8b e9                	mov    ebp,ecx
  50ac7f:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50ac82:	84 c9                	test   cl,cl
  50ac84:	56                   	push   esi
  50ac85:	74 4c                	je     0x50acd3
  50ac87:	6a 1b                	push   0x1b
  50ac89:	33 f6                	xor    esi,esi
  50ac8b:	68 20 29 89 00       	push   0x892920
  50ac90:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  50ac94:	c7 44 24 2c 0f 00 00 	mov    DWORD PTR [esp+0x2c],0xf
  50ac9b:	00 
  50ac9c:	89 74 24 28          	mov    DWORD PTR [esp+0x28],esi
  50aca0:	c6 44 24 18 00       	mov    BYTE PTR [esp+0x18],0x0
  50aca5:	e8 06 57 f2 ff       	call   0x4303b0
  50acaa:	8d 44 24 0c          	lea    eax,[esp+0xc]
  50acae:	50                   	push   eax
  50acaf:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  50acb3:	89 74 24 5c          	mov    DWORD PTR [esp+0x5c],esi
  50acb7:	e8 94 80 f2 ff       	call   0x432d50
  50acbc:	68 78 9f 8c 00       	push   0x8c9f78
  50acc1:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  50acc5:	51                   	push   ecx
  50acc6:	c7 44 24 30 c0 f2 8b 	mov    DWORD PTR [esp+0x30],0x8bf2c0
  50accd:	00 
  50acce:	e8 dd a9 2b 00       	call   0x7c56b0
  50acd3:	53                   	push   ebx
  50acd4:	8b d8                	mov    ebx,eax
  50acd6:	57                   	push   edi
  50acd7:	8d 4c 24 6c          	lea    ecx,[esp+0x6c]
  50acdb:	89 5c 24 10          	mov    DWORD PTR [esp+0x10],ebx
  50acdf:	e8 fc 59 ff ff       	call   0x5006e0
  50ace4:	8b 03                	mov    eax,DWORD PTR [ebx]
  50ace6:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50ace9:	84 c9                	test   cl,cl
  50aceb:	74 05                	je     0x50acf2
  50aced:	8b 7b 08             	mov    edi,DWORD PTR [ebx+0x8]
  50acf0:	eb 19                	jmp    0x50ad0b
  50acf2:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  50acf5:	8a 4a 15             	mov    cl,BYTE PTR [edx+0x15]
  50acf8:	84 c9                	test   cl,cl
  50acfa:	74 04                	je     0x50ad00
  50acfc:	8b f8                	mov    edi,eax
  50acfe:	eb 0b                	jmp    0x50ad0b
  50ad00:	8b 4c 24 6c          	mov    ecx,DWORD PTR [esp+0x6c]
  50ad04:	3b cb                	cmp    ecx,ebx
  50ad06:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  50ad09:	75 6e                	jne    0x50ad79
  50ad0b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50ad0e:	84 c0                	test   al,al
  50ad10:	8b 73 04             	mov    esi,DWORD PTR [ebx+0x4]
  50ad13:	75 03                	jne    0x50ad18
  50ad15:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  50ad18:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  50ad1b:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  50ad1e:	75 05                	jne    0x50ad25
  50ad20:	89 78 04             	mov    DWORD PTR [eax+0x4],edi
  50ad23:	eb 0b                	jmp    0x50ad30
  50ad25:	39 1e                	cmp    DWORD PTR [esi],ebx
  50ad27:	75 04                	jne    0x50ad2d
  50ad29:	89 3e                	mov    DWORD PTR [esi],edi
  50ad2b:	eb 03                	jmp    0x50ad30
  50ad2d:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50ad30:	8b 5d 04             	mov    ebx,DWORD PTR [ebp+0x4]
  50ad33:	8b 03                	mov    eax,DWORD PTR [ebx]
  50ad35:	3b 44 24 10          	cmp    eax,DWORD PTR [esp+0x10]
  50ad39:	75 16                	jne    0x50ad51
  50ad3b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50ad3e:	84 c0                	test   al,al
  50ad40:	74 04                	je     0x50ad46
  50ad42:	8b c6                	mov    eax,esi
  50ad44:	eb 09                	jmp    0x50ad4f
  50ad46:	57                   	push   edi
  50ad47:	e8 44 58 ff ff       	call   0x500590
  50ad4c:	83 c4 04             	add    esp,0x4
  50ad4f:	89 03                	mov    DWORD PTR [ebx],eax
  50ad51:	8b 5d 04             	mov    ebx,DWORD PTR [ebp+0x4]
  50ad54:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  50ad58:	39 4b 08             	cmp    DWORD PTR [ebx+0x8],ecx
  50ad5b:	75 74                	jne    0x50add1
  50ad5d:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50ad60:	84 c0                	test   al,al
  50ad62:	74 07                	je     0x50ad6b
  50ad64:	8b c6                	mov    eax,esi
  50ad66:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  50ad69:	eb 66                	jmp    0x50add1
  50ad6b:	57                   	push   edi
  50ad6c:	e8 ff 57 ff ff       	call   0x500570
  50ad71:	83 c4 04             	add    esp,0x4
  50ad74:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  50ad77:	eb 58                	jmp    0x50add1
  50ad79:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50ad7c:	8b 13                	mov    edx,DWORD PTR [ebx]
  50ad7e:	89 11                	mov    DWORD PTR [ecx],edx
  50ad80:	3b 4b 08             	cmp    ecx,DWORD PTR [ebx+0x8]
  50ad83:	75 04                	jne    0x50ad89
  50ad85:	8b f1                	mov    esi,ecx
  50ad87:	eb 1b                	jmp    0x50ada4
  50ad89:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  50ad8c:	84 c0                	test   al,al
  50ad8e:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  50ad91:	75 03                	jne    0x50ad96
  50ad93:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  50ad96:	89 3e                	mov    DWORD PTR [esi],edi
  50ad98:	8b 43 08             	mov    eax,DWORD PTR [ebx+0x8]
  50ad9b:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  50ad9e:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  50ada1:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  50ada4:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  50ada7:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  50adaa:	75 05                	jne    0x50adb1
  50adac:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50adaf:	eb 0e                	jmp    0x50adbf
  50adb1:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  50adb4:	39 18                	cmp    DWORD PTR [eax],ebx
  50adb6:	75 04                	jne    0x50adbc
  50adb8:	89 08                	mov    DWORD PTR [eax],ecx
  50adba:	eb 03                	jmp    0x50adbf
  50adbc:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50adbf:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  50adc2:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  50adc5:	8a 53 14             	mov    dl,BYTE PTR [ebx+0x14]
  50adc8:	8a 41 14             	mov    al,BYTE PTR [ecx+0x14]
  50adcb:	88 51 14             	mov    BYTE PTR [ecx+0x14],dl
  50adce:	88 43 14             	mov    BYTE PTR [ebx+0x14],al
  50add1:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50add5:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  50add8:	b3 01                	mov    bl,0x1
  50adda:	3a cb                	cmp    cl,bl
  50addc:	0f 85 ff 00 00 00    	jne    0x50aee1
  50ade2:	8b 4d 04             	mov    ecx,DWORD PTR [ebp+0x4]
  50ade5:	3b 79 04             	cmp    edi,DWORD PTR [ecx+0x4]
  50ade8:	0f 84 f0 00 00 00    	je     0x50aede
  50adee:	8b ff                	mov    edi,edi
  50adf0:	38 5f 14             	cmp    BYTE PTR [edi+0x14],bl
  50adf3:	0f 85 e5 00 00 00    	jne    0x50aede
  50adf9:	8b 06                	mov    eax,DWORD PTR [esi]
  50adfb:	3b f8                	cmp    edi,eax
  50adfd:	75 67                	jne    0x50ae66
  50adff:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50ae02:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  50ae05:	84 c9                	test   cl,cl
  50ae07:	75 12                	jne    0x50ae1b
  50ae09:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50ae0c:	56                   	push   esi
  50ae0d:	8b cd                	mov    ecx,ebp
  50ae0f:	c6 46 14 00          	mov    BYTE PTR [esi+0x14],0x0
  50ae13:	e8 78 9a ff ff       	call   0x504890
  50ae18:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50ae1b:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50ae1e:	84 c9                	test   cl,cl
  50ae20:	75 76                	jne    0x50ae98
  50ae22:	8b 10                	mov    edx,DWORD PTR [eax]
  50ae24:	38 5a 14             	cmp    BYTE PTR [edx+0x14],bl
  50ae27:	75 08                	jne    0x50ae31
  50ae29:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  50ae2c:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50ae2f:	74 63                	je     0x50ae94
  50ae31:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  50ae34:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50ae37:	75 14                	jne    0x50ae4d
  50ae39:	8b 10                	mov    edx,DWORD PTR [eax]
  50ae3b:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50ae3e:	50                   	push   eax
  50ae3f:	8b cd                	mov    ecx,ebp
  50ae41:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  50ae45:	e8 96 55 ff ff       	call   0x5003e0
  50ae4a:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50ae4d:	8a 4e 14             	mov    cl,BYTE PTR [esi+0x14]
  50ae50:	88 48 14             	mov    BYTE PTR [eax+0x14],cl
  50ae53:	88 5e 14             	mov    BYTE PTR [esi+0x14],bl
  50ae56:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50ae59:	56                   	push   esi
  50ae5a:	8b cd                	mov    ecx,ebp
  50ae5c:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50ae5f:	e8 2c 9a ff ff       	call   0x504890
  50ae64:	eb 78                	jmp    0x50aede
  50ae66:	8a 48 14             	mov    cl,BYTE PTR [eax+0x14]
  50ae69:	84 c9                	test   cl,cl
  50ae6b:	75 11                	jne    0x50ae7e
  50ae6d:	88 58 14             	mov    BYTE PTR [eax+0x14],bl
  50ae70:	56                   	push   esi
  50ae71:	8b cd                	mov    ecx,ebp
  50ae73:	c6 46 14 00          	mov    BYTE PTR [esi+0x14],0x0
  50ae77:	e8 64 55 ff ff       	call   0x5003e0
  50ae7c:	8b 06                	mov    eax,DWORD PTR [esi]
  50ae7e:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  50ae81:	84 c9                	test   cl,cl
  50ae83:	75 13                	jne    0x50ae98
  50ae85:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50ae88:	38 5a 14             	cmp    BYTE PTR [edx+0x14],bl
  50ae8b:	75 20                	jne    0x50aead
  50ae8d:	8b 08                	mov    ecx,DWORD PTR [eax]
  50ae8f:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50ae92:	75 19                	jne    0x50aead
  50ae94:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  50ae98:	8b 55 04             	mov    edx,DWORD PTR [ebp+0x4]
  50ae9b:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  50ae9e:	8b fe                	mov    edi,esi
  50aea0:	3b f8                	cmp    edi,eax
  50aea2:	8b 76 04             	mov    esi,DWORD PTR [esi+0x4]
  50aea5:	0f 85 45 ff ff ff    	jne    0x50adf0
  50aeab:	eb 31                	jmp    0x50aede
  50aead:	8b 08                	mov    ecx,DWORD PTR [eax]
  50aeaf:	38 59 14             	cmp    BYTE PTR [ecx+0x14],bl
  50aeb2:	75 14                	jne    0x50aec8
  50aeb4:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50aeb7:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50aeba:	50                   	push   eax
  50aebb:	8b cd                	mov    ecx,ebp
  50aebd:	c6 40 14 00          	mov    BYTE PTR [eax+0x14],0x0
  50aec1:	e8 ca 99 ff ff       	call   0x504890
  50aec6:	8b 06                	mov    eax,DWORD PTR [esi]
  50aec8:	8a 4e 14             	mov    cl,BYTE PTR [esi+0x14]
  50aecb:	88 48 14             	mov    BYTE PTR [eax+0x14],cl
  50aece:	88 5e 14             	mov    BYTE PTR [esi+0x14],bl
  50aed1:	8b 10                	mov    edx,DWORD PTR [eax]
  50aed3:	56                   	push   esi
  50aed4:	8b cd                	mov    ecx,ebp
  50aed6:	88 5a 14             	mov    BYTE PTR [edx+0x14],bl
  50aed9:	e8 02 55 ff ff       	call   0x5003e0
  50aede:	88 5f 14             	mov    BYTE PTR [edi+0x14],bl
  50aee1:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50aee5:	6a 00                	push   0x0
  50aee7:	6a 18                	push   0x18
  50aee9:	50                   	push   eax
  50aeea:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50aeef:	e8 7c 54 0c 00       	call   0x5d0370
  50aef4:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  50aef7:	85 c0                	test   eax,eax
  50aef9:	5f                   	pop    edi
  50aefa:	5b                   	pop    ebx
  50aefb:	76 04                	jbe    0x50af01
  50aefd:	48                   	dec    eax
  50aefe:	89 45 08             	mov    DWORD PTR [ebp+0x8],eax
  50af01:	8b 4c 24 64          	mov    ecx,DWORD PTR [esp+0x64]
  50af05:	8b 44 24 60          	mov    eax,DWORD PTR [esp+0x60]
  50af09:	89 08                	mov    DWORD PTR [eax],ecx
  50af0b:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  50af0f:	5e                   	pop    esi
  50af10:	5d                   	pop    ebp
  50af11:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50af18:	83 c4 54             	add    esp,0x54
  50af1b:	c2 08 00             	ret    0x8
  50af1e:	cc                   	int3
  50af1f:	cc                   	int3
  50af20:	55                   	push   ebp
  50af21:	8d a9 78 03 00 00    	lea    ebp,[ecx+0x378]
  50af27:	56                   	push   esi
  50af28:	8b 75 00             	mov    esi,DWORD PTR [ebp+0x0]
  50af2b:	3b f5                	cmp    esi,ebp
  50af2d:	74 26                	je     0x50af55
  50af2f:	57                   	push   edi
  50af30:	f6 46 18 02          	test   BYTE PTR [esi+0x18],0x2
  50af34:	8b 3e                	mov    edi,DWORD PTR [esi]
  50af36:	75 18                	jne    0x50af50
  50af38:	8b ce                	mov    ecx,esi
  50af3a:	e8 81 e5 ff ff       	call   0x5094c0
  50af3f:	a1 68 60 91 00       	mov    eax,ds:0x916068
  50af44:	56                   	push   esi
  50af45:	50                   	push   eax
  50af46:	e8 55 8d f5 ff       	call   0x463ca0
  50af4b:	83 c4 08             	add    esp,0x8
  50af4e:	8b f7                	mov    esi,edi
  50af50:	3b f5                	cmp    esi,ebp
  50af52:	75 dc                	jne    0x50af30
  50af54:	5f                   	pop    edi
  50af55:	8b 0d 50 6a 91 00    	mov    ecx,DWORD PTR ds:0x916a50
  50af5b:	8b 15 54 6a 91 00    	mov    edx,DWORD PTR ds:0x916a54
  50af61:	68 c8 00 00 00       	push   0xc8
  50af66:	51                   	push   ecx
  50af67:	68 f4 01 00 00       	push   0x1f4
  50af6c:	52                   	push   edx
  50af6d:	6a 2e                	push   0x2e
  50af6f:	6a 00                	push   0x0
  50af71:	68 00 04 00 00       	push   0x400
  50af76:	6a 00                	push   0x0
  50af78:	e8 f3 b7 1b 00       	call   0x6c6770
  50af7d:	83 c4 20             	add    esp,0x20
  50af80:	5e                   	pop    esi
  50af81:	5d                   	pop    ebp
  50af82:	c3                   	ret
  50af83:	cc                   	int3
  50af84:	cc                   	int3
  50af85:	cc                   	int3
  50af86:	cc                   	int3
  50af87:	cc                   	int3
  50af88:	cc                   	int3
  50af89:	cc                   	int3
  50af8a:	cc                   	int3
  50af8b:	cc                   	int3
  50af8c:	cc                   	int3
  50af8d:	cc                   	int3
  50af8e:	cc                   	int3
  50af8f:	cc                   	int3
  50af90:	a0 ec 86 8f 00       	mov    al,ds:0x8f86ec
  50af95:	83 ec 0c             	sub    esp,0xc
  50af98:	84 c0                	test   al,al
  50af9a:	57                   	push   edi
  50af9b:	8b f9                	mov    edi,ecx
  50af9d:	0f 84 83 01 00 00    	je     0x50b126
  50afa3:	8b 47 18             	mov    eax,DWORD PTR [edi+0x18]
  50afa6:	8b c8                	mov    ecx,eax
  50afa8:	c1 e9 04             	shr    ecx,0x4
  50afab:	f6 c1 01             	test   cl,0x1
  50afae:	0f 84 72 01 00 00    	je     0x50b126
  50afb4:	a9 00 00 02 00       	test   eax,0x20000
  50afb9:	74 07                	je     0x50afc2
  50afbb:	c6 44 24 07 01       	mov    BYTE PTR [esp+0x7],0x1
  50afc0:	eb 2a                	jmp    0x50afec
  50afc2:	8b 57 64             	mov    edx,DWORD PTR [edi+0x64]
  50afc5:	c1 e8 12             	shr    eax,0x12
  50afc8:	f7 d0                	not    eax
  50afca:	68 33 33 33 3f       	push   0x3f333333
  50afcf:	83 e0 01             	and    eax,0x1
  50afd2:	50                   	push   eax
  50afd3:	8b c2                	mov    eax,edx
  50afd5:	50                   	push   eax
  50afd6:	8d 4f 50             	lea    ecx,[edi+0x50]
  50afd9:	51                   	push   ecx
  50afda:	b9 c0 66 91 00       	mov    ecx,0x9166c0
  50afdf:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  50afe3:	e8 18 90 ff ff       	call   0x504000
  50afe8:	88 44 24 07          	mov    BYTE PTR [esp+0x7],al
  50afec:	8d 47 08             	lea    eax,[edi+0x8]
  50afef:	56                   	push   esi
  50aff0:	8b 30                	mov    esi,DWORD PTR [eax]
  50aff2:	3b f0                	cmp    esi,eax
  50aff4:	0f 84 2b 01 00 00    	je     0x50b125
  50affa:	53                   	push   ebx
  50affb:	55                   	push   ebp
  50affc:	8d 64 24 00          	lea    esp,[esp+0x0]
  50b000:	a0 ec 86 8f 00       	mov    al,ds:0x8f86ec
  50b005:	84 c0                	test   al,al
  50b007:	8b 1e                	mov    ebx,DWORD PTR [esi]
  50b009:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  50b010:	00 
  50b011:	74 20                	je     0x50b033
  50b013:	8b 56 18             	mov    edx,DWORD PTR [esi+0x18]
  50b016:	c1 ea 04             	shr    edx,0x4
  50b019:	f6 c2 01             	test   dl,0x1
  50b01c:	74 15                	je     0x50b033
  50b01e:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  50b022:	8d 44 24 14          	lea    eax,[esp+0x14]
  50b026:	50                   	push   eax
  50b027:	56                   	push   esi
  50b028:	51                   	push   ecx
  50b029:	8d 4e 08             	lea    ecx,[esi+0x8]
  50b02c:	e8 5f 41 ff ff       	call   0x4ff190
  50b031:	eb 02                	jmp    0x50b035
  50b033:	32 c0                	xor    al,al
  50b035:	84 c0                	test   al,al
  50b037:	8b 6e 08             	mov    ebp,DWORD PTR [esi+0x8]
  50b03a:	74 31                	je     0x50b06d
  50b03c:	8a 44 24 13          	mov    al,BYTE PTR [esp+0x13]
  50b040:	84 c0                	test   al,al
  50b042:	74 29                	je     0x50b06d
  50b044:	d9 44 24 14          	fld    DWORD PTR [esp+0x14]
  50b048:	d8 44 24 20          	fadd   DWORD PTR [esp+0x20]
  50b04c:	d9 54 24 18          	fst    DWORD PTR [esp+0x18]
  50b050:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  50b056:	df e0                	fnstsw ax
  50b058:	f6 c4 41             	test   ah,0x41
  50b05b:	75 10                	jne    0x50b06d
  50b05d:	8b 57 68             	mov    edx,DWORD PTR [edi+0x68]
  50b060:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  50b064:	52                   	push   edx
  50b065:	50                   	push   eax
  50b066:	8b ce                	mov    ecx,esi
  50b068:	e8 c3 ea ff ff       	call   0x509b30
  50b06d:	83 fd 06             	cmp    ebp,0x6
  50b070:	75 63                	jne    0x50b0d5
  50b072:	8b 4e 18             	mov    ecx,DWORD PTR [esi+0x18]
  50b075:	c1 e9 03             	shr    ecx,0x3
  50b078:	f6 c1 01             	test   cl,0x1
  50b07b:	75 21                	jne    0x50b09e
  50b07d:	8b 86 80 00 00 00    	mov    eax,DWORD PTR [esi+0x80]
  50b083:	8d 8e 80 00 00 00    	lea    ecx,[esi+0x80]
  50b089:	3b c1                	cmp    eax,ecx
  50b08b:	74 0d                	je     0x50b09a
  50b08d:	8d 49 00             	lea    ecx,[ecx+0x0]
  50b090:	83 48 5c 01          	or     DWORD PTR [eax+0x5c],0x1
  50b094:	8b 00                	mov    eax,DWORD PTR [eax]
  50b096:	3b c1                	cmp    eax,ecx
  50b098:	75 f6                	jne    0x50b090
  50b09a:	83 4e 18 08          	or     DWORD PTR [esi+0x18],0x8
  50b09e:	66 83 7e 1c 00       	cmp    WORD PTR [esi+0x1c],0x0
  50b0a3:	75 30                	jne    0x50b0d5
  50b0a5:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50b0a8:	8b 06                	mov    eax,DWORD PTR [esi]
  50b0aa:	89 01                	mov    DWORD PTR [ecx],eax
  50b0ac:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50b0af:	66 ff 4f 1c          	dec    WORD PTR [edi+0x1c]
  50b0b3:	8b ce                	mov    ecx,esi
  50b0b5:	e8 d6 cd ff ff       	call   0x507e90
  50b0ba:	8b 15 64 60 91 00    	mov    edx,DWORD PTR ds:0x916064
  50b0c0:	56                   	push   esi
  50b0c1:	52                   	push   edx
  50b0c2:	e8 d9 8b f5 ff       	call   0x463ca0
  50b0c7:	a1 54 6a 91 00       	mov    eax,ds:0x916a54
  50b0cc:	83 c4 08             	add    esp,0x8
  50b0cf:	48                   	dec    eax
  50b0d0:	a3 54 6a 91 00       	mov    ds:0x916a54,eax
  50b0d5:	8b 47 18             	mov    eax,DWORD PTR [edi+0x18]
  50b0d8:	c1 e8 13             	shr    eax,0x13
  50b0db:	a8 01                	test   al,0x1
  50b0dd:	74 37                	je     0x50b116
  50b0df:	66 83 7e 1c 00       	cmp    WORD PTR [esi+0x1c],0x0
  50b0e4:	75 30                	jne    0x50b116
  50b0e6:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50b0e9:	8b 06                	mov    eax,DWORD PTR [esi]
  50b0eb:	89 01                	mov    DWORD PTR [ecx],eax
  50b0ed:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50b0f0:	66 ff 4f 1c          	dec    WORD PTR [edi+0x1c]
  50b0f4:	8b ce                	mov    ecx,esi
  50b0f6:	e8 95 cd ff ff       	call   0x507e90
  50b0fb:	8b 0d 64 60 91 00    	mov    ecx,DWORD PTR ds:0x916064
  50b101:	56                   	push   esi
  50b102:	51                   	push   ecx
  50b103:	e8 98 8b f5 ff       	call   0x463ca0
  50b108:	a1 54 6a 91 00       	mov    eax,ds:0x916a54
  50b10d:	83 c4 08             	add    esp,0x8
  50b110:	48                   	dec    eax
  50b111:	a3 54 6a 91 00       	mov    ds:0x916a54,eax
  50b116:	8d 47 08             	lea    eax,[edi+0x8]
  50b119:	3b d8                	cmp    ebx,eax
  50b11b:	8b f3                	mov    esi,ebx
  50b11d:	0f 85 dd fe ff ff    	jne    0x50b000
  50b123:	5d                   	pop    ebp
  50b124:	5b                   	pop    ebx
  50b125:	5e                   	pop    esi
  50b126:	5f                   	pop    edi
  50b127:	83 c4 0c             	add    esp,0xc
  50b12a:	c2 04 00             	ret    0x4
  50b12d:	cc                   	int3
  50b12e:	cc                   	int3
  50b12f:	cc                   	int3
  50b130:	6a ff                	push   0xffffffff
  50b132:	68 c8 df 86 00       	push   0x86dfc8
  50b137:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50b13d:	50                   	push   eax
  50b13e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50b145:	83 ec 44             	sub    esp,0x44
  50b148:	6a 12                	push   0x12
  50b14a:	68 0c 29 89 00       	push   0x89290c
  50b14f:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  50b153:	c7 44 24 20 0f 00 00 	mov    DWORD PTR [esp+0x20],0xf
  50b15a:	00 
  50b15b:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  50b162:	00 
  50b163:	c6 44 24 0c 00       	mov    BYTE PTR [esp+0xc],0x0
  50b168:	e8 43 52 f2 ff       	call   0x4303b0
  50b16d:	8d 04 24             	lea    eax,[esp]
  50b170:	50                   	push   eax
  50b171:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  50b175:	c7 44 24 50 00 00 00 	mov    DWORD PTR [esp+0x50],0x0
  50b17c:	00 
  50b17d:	e8 ce 7b f2 ff       	call   0x432d50
  50b182:	68 a8 9c 8c 00       	push   0x8c9ca8
  50b187:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  50b18b:	51                   	push   ecx
  50b18c:	c7 44 24 24 90 f2 8b 	mov    DWORD PTR [esp+0x24],0x8bf290
  50b193:	00 
  50b194:	e8 17 a5 2b 00       	call   0x7c56b0
  50b199:	cc                   	int3
  50b19a:	cc                   	int3
  50b19b:	cc                   	int3
  50b19c:	cc                   	int3
  50b19d:	cc                   	int3
  50b19e:	cc                   	int3
  50b19f:	cc                   	int3
  50b1a0:	51                   	push   ecx
  50b1a1:	55                   	push   ebp
  50b1a2:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  50b1a6:	56                   	push   esi
  50b1a7:	57                   	push   edi
  50b1a8:	8b f9                	mov    edi,ecx
  50b1aa:	8b 77 04             	mov    esi,DWORD PTR [edi+0x4]
  50b1ad:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b1b0:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b1b3:	84 d2                	test   dl,dl
  50b1b5:	b1 01                	mov    cl,0x1
  50b1b7:	88 4c 24 0c          	mov    BYTE PTR [esp+0xc],cl
  50b1bb:	75 20                	jne    0x50b1dd
  50b1bd:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  50b1c0:	3b 50 0c             	cmp    edx,DWORD PTR [eax+0xc]
  50b1c3:	0f 92 c1             	setb   cl
  50b1c6:	84 c9                	test   cl,cl
  50b1c8:	8b f0                	mov    esi,eax
  50b1ca:	88 4c 24 0c          	mov    BYTE PTR [esp+0xc],cl
  50b1ce:	74 04                	je     0x50b1d4
  50b1d0:	8b 00                	mov    eax,DWORD PTR [eax]
  50b1d2:	eb 03                	jmp    0x50b1d7
  50b1d4:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50b1d7:	80 78 15 00          	cmp    BYTE PTR [eax+0x15],0x0
  50b1db:	74 e3                	je     0x50b1c0
  50b1dd:	84 c9                	test   cl,cl
  50b1df:	8b d6                	mov    edx,esi
  50b1e1:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  50b1e5:	74 33                	je     0x50b21a
  50b1e7:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b1ea:	3b 30                	cmp    esi,DWORD PTR [eax]
  50b1ec:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50b1f0:	75 1f                	jne    0x50b211
  50b1f2:	55                   	push   ebp
  50b1f3:	56                   	push   esi
  50b1f4:	6a 01                	push   0x1
  50b1f6:	51                   	push   ecx
  50b1f7:	8b cf                	mov    ecx,edi
  50b1f9:	e8 42 f4 ff ff       	call   0x50a640
  50b1fe:	8b 10                	mov    edx,DWORD PTR [eax]
  50b200:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50b204:	5f                   	pop    edi
  50b205:	5e                   	pop    esi
  50b206:	c6 40 04 01          	mov    BYTE PTR [eax+0x4],0x1
  50b20a:	89 10                	mov    DWORD PTR [eax],edx
  50b20c:	5d                   	pop    ebp
  50b20d:	59                   	pop    ecx
  50b20e:	c2 08 00             	ret    0x8
  50b211:	e8 0a 54 ff ff       	call   0x500620
  50b216:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  50b21a:	8b 42 0c             	mov    eax,DWORD PTR [edx+0xc]
  50b21d:	3b 45 00             	cmp    eax,DWORD PTR [ebp+0x0]
  50b220:	73 26                	jae    0x50b248
  50b222:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  50b226:	55                   	push   ebp
  50b227:	56                   	push   esi
  50b228:	51                   	push   ecx
  50b229:	8d 54 24 24          	lea    edx,[esp+0x24]
  50b22d:	52                   	push   edx
  50b22e:	8b cf                	mov    ecx,edi
  50b230:	e8 0b f4 ff ff       	call   0x50a640
  50b235:	8b 08                	mov    ecx,DWORD PTR [eax]
  50b237:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50b23b:	5f                   	pop    edi
  50b23c:	5e                   	pop    esi
  50b23d:	89 08                	mov    DWORD PTR [eax],ecx
  50b23f:	c6 40 04 01          	mov    BYTE PTR [eax+0x4],0x1
  50b243:	5d                   	pop    ebp
  50b244:	59                   	pop    ecx
  50b245:	c2 08 00             	ret    0x8
  50b248:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50b24c:	5f                   	pop    edi
  50b24d:	5e                   	pop    esi
  50b24e:	c6 40 04 00          	mov    BYTE PTR [eax+0x4],0x0
  50b252:	89 10                	mov    DWORD PTR [eax],edx
  50b254:	5d                   	pop    ebp
  50b255:	59                   	pop    ecx
  50b256:	c2 08 00             	ret    0x8
  50b259:	cc                   	int3
  50b25a:	cc                   	int3
  50b25b:	cc                   	int3
  50b25c:	cc                   	int3
  50b25d:	cc                   	int3
  50b25e:	cc                   	int3
  50b25f:	cc                   	int3
  50b260:	53                   	push   ebx
  50b261:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  50b265:	56                   	push   esi
  50b266:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  50b26a:	57                   	push   edi
  50b26b:	8b f9                	mov    edi,ecx
  50b26d:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b270:	3b 30                	cmp    esi,DWORD PTR [eax]
  50b272:	75 38                	jne    0x50b2ac
  50b274:	3b d8                	cmp    ebx,eax
  50b276:	75 34                	jne    0x50b2ac
  50b278:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50b27b:	50                   	push   eax
  50b27c:	8b cf                	mov    ecx,edi
  50b27e:	e8 dd 92 ff ff       	call   0x504560
  50b283:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b286:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50b289:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b28c:	c7 47 08 00 00 00 00 	mov    DWORD PTR [edi+0x8],0x0
  50b293:	89 00                	mov    DWORD PTR [eax],eax
  50b295:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b298:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  50b29b:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50b29e:	8b 11                	mov    edx,DWORD PTR [ecx]
  50b2a0:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50b2a4:	5f                   	pop    edi
  50b2a5:	5e                   	pop    esi
  50b2a6:	89 10                	mov    DWORD PTR [eax],edx
  50b2a8:	5b                   	pop    ebx
  50b2a9:	c2 0c 00             	ret    0xc
  50b2ac:	3b f3                	cmp    esi,ebx
  50b2ae:	74 5b                	je     0x50b30b
  50b2b0:	8a 46 15             	mov    al,BYTE PTR [esi+0x15]
  50b2b3:	84 c0                	test   al,al
  50b2b5:	8b ce                	mov    ecx,esi
  50b2b7:	75 41                	jne    0x50b2fa
  50b2b9:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50b2bc:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b2bf:	84 d2                	test   dl,dl
  50b2c1:	75 1a                	jne    0x50b2dd
  50b2c3:	8b f0                	mov    esi,eax
  50b2c5:	8b 06                	mov    eax,DWORD PTR [esi]
  50b2c7:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b2ca:	84 d2                	test   dl,dl
  50b2cc:	75 2c                	jne    0x50b2fa
  50b2ce:	8b ff                	mov    edi,edi
  50b2d0:	8b f0                	mov    esi,eax
  50b2d2:	8b 06                	mov    eax,DWORD PTR [esi]
  50b2d4:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b2d7:	84 d2                	test   dl,dl
  50b2d9:	74 f5                	je     0x50b2d0
  50b2db:	eb 1d                	jmp    0x50b2fa
  50b2dd:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b2e0:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b2e3:	84 d2                	test   dl,dl
  50b2e5:	75 11                	jne    0x50b2f8
  50b2e7:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  50b2ea:	75 0c                	jne    0x50b2f8
  50b2ec:	8b f0                	mov    esi,eax
  50b2ee:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50b2f1:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b2f4:	84 d2                	test   dl,dl
  50b2f6:	74 ef                	je     0x50b2e7
  50b2f8:	8b f0                	mov    esi,eax
  50b2fa:	51                   	push   ecx
  50b2fb:	8d 44 24 18          	lea    eax,[esp+0x18]
  50b2ff:	50                   	push   eax
  50b300:	8b cf                	mov    ecx,edi
  50b302:	e8 99 f6 ff ff       	call   0x50a9a0
  50b307:	3b f3                	cmp    esi,ebx
  50b309:	75 a5                	jne    0x50b2b0
  50b30b:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50b30f:	5f                   	pop    edi
  50b310:	89 30                	mov    DWORD PTR [eax],esi
  50b312:	5e                   	pop    esi
  50b313:	5b                   	pop    ebx
  50b314:	c2 0c 00             	ret    0xc
  50b317:	cc                   	int3
  50b318:	cc                   	int3
  50b319:	cc                   	int3
  50b31a:	cc                   	int3
  50b31b:	cc                   	int3
  50b31c:	cc                   	int3
  50b31d:	cc                   	int3
  50b31e:	cc                   	int3
  50b31f:	cc                   	int3
  50b320:	51                   	push   ecx
  50b321:	55                   	push   ebp
  50b322:	8b 6c 24 10          	mov    ebp,DWORD PTR [esp+0x10]
  50b326:	56                   	push   esi
  50b327:	57                   	push   edi
  50b328:	8b f9                	mov    edi,ecx
  50b32a:	8b 77 04             	mov    esi,DWORD PTR [edi+0x4]
  50b32d:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b330:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b333:	84 d2                	test   dl,dl
  50b335:	b1 01                	mov    cl,0x1
  50b337:	88 4c 24 0c          	mov    BYTE PTR [esp+0xc],cl
  50b33b:	75 20                	jne    0x50b35d
  50b33d:	8b 55 00             	mov    edx,DWORD PTR [ebp+0x0]
  50b340:	3b 50 0c             	cmp    edx,DWORD PTR [eax+0xc]
  50b343:	0f 92 c1             	setb   cl
  50b346:	84 c9                	test   cl,cl
  50b348:	8b f0                	mov    esi,eax
  50b34a:	88 4c 24 0c          	mov    BYTE PTR [esp+0xc],cl
  50b34e:	74 04                	je     0x50b354
  50b350:	8b 00                	mov    eax,DWORD PTR [eax]
  50b352:	eb 03                	jmp    0x50b357
  50b354:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50b357:	80 78 15 00          	cmp    BYTE PTR [eax+0x15],0x0
  50b35b:	74 e3                	je     0x50b340
  50b35d:	84 c9                	test   cl,cl
  50b35f:	8b d6                	mov    edx,esi
  50b361:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  50b365:	74 33                	je     0x50b39a
  50b367:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b36a:	3b 30                	cmp    esi,DWORD PTR [eax]
  50b36c:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50b370:	75 1f                	jne    0x50b391
  50b372:	55                   	push   ebp
  50b373:	56                   	push   esi
  50b374:	6a 01                	push   0x1
  50b376:	51                   	push   ecx
  50b377:	8b cf                	mov    ecx,edi
  50b379:	e8 72 f4 ff ff       	call   0x50a7f0
  50b37e:	8b 10                	mov    edx,DWORD PTR [eax]
  50b380:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50b384:	5f                   	pop    edi
  50b385:	5e                   	pop    esi
  50b386:	c6 40 04 01          	mov    BYTE PTR [eax+0x4],0x1
  50b38a:	89 10                	mov    DWORD PTR [eax],edx
  50b38c:	5d                   	pop    ebp
  50b38d:	59                   	pop    ecx
  50b38e:	c2 08 00             	ret    0x8
  50b391:	e8 ea 52 ff ff       	call   0x500680
  50b396:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  50b39a:	8b 42 0c             	mov    eax,DWORD PTR [edx+0xc]
  50b39d:	3b 45 00             	cmp    eax,DWORD PTR [ebp+0x0]
  50b3a0:	73 26                	jae    0x50b3c8
  50b3a2:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  50b3a6:	55                   	push   ebp
  50b3a7:	56                   	push   esi
  50b3a8:	51                   	push   ecx
  50b3a9:	8d 54 24 24          	lea    edx,[esp+0x24]
  50b3ad:	52                   	push   edx
  50b3ae:	8b cf                	mov    ecx,edi
  50b3b0:	e8 3b f4 ff ff       	call   0x50a7f0
  50b3b5:	8b 08                	mov    ecx,DWORD PTR [eax]
  50b3b7:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50b3bb:	5f                   	pop    edi
  50b3bc:	5e                   	pop    esi
  50b3bd:	89 08                	mov    DWORD PTR [eax],ecx
  50b3bf:	c6 40 04 01          	mov    BYTE PTR [eax+0x4],0x1
  50b3c3:	5d                   	pop    ebp
  50b3c4:	59                   	pop    ecx
  50b3c5:	c2 08 00             	ret    0x8
  50b3c8:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50b3cc:	5f                   	pop    edi
  50b3cd:	5e                   	pop    esi
  50b3ce:	c6 40 04 00          	mov    BYTE PTR [eax+0x4],0x0
  50b3d2:	89 10                	mov    DWORD PTR [eax],edx
  50b3d4:	5d                   	pop    ebp
  50b3d5:	59                   	pop    ecx
  50b3d6:	c2 08 00             	ret    0x8
  50b3d9:	cc                   	int3
  50b3da:	cc                   	int3
  50b3db:	cc                   	int3
  50b3dc:	cc                   	int3
  50b3dd:	cc                   	int3
  50b3de:	cc                   	int3
  50b3df:	cc                   	int3
  50b3e0:	53                   	push   ebx
  50b3e1:	8b 5c 24 10          	mov    ebx,DWORD PTR [esp+0x10]
  50b3e5:	56                   	push   esi
  50b3e6:	8b 74 24 10          	mov    esi,DWORD PTR [esp+0x10]
  50b3ea:	57                   	push   edi
  50b3eb:	8b f9                	mov    edi,ecx
  50b3ed:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b3f0:	3b 30                	cmp    esi,DWORD PTR [eax]
  50b3f2:	75 38                	jne    0x50b42c
  50b3f4:	3b d8                	cmp    ebx,eax
  50b3f6:	75 34                	jne    0x50b42c
  50b3f8:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50b3fb:	50                   	push   eax
  50b3fc:	8b cf                	mov    ecx,edi
  50b3fe:	e8 1d 96 ff ff       	call   0x504a20
  50b403:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b406:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50b409:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b40c:	c7 47 08 00 00 00 00 	mov    DWORD PTR [edi+0x8],0x0
  50b413:	89 00                	mov    DWORD PTR [eax],eax
  50b415:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b418:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  50b41b:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50b41e:	8b 11                	mov    edx,DWORD PTR [ecx]
  50b420:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50b424:	5f                   	pop    edi
  50b425:	5e                   	pop    esi
  50b426:	89 10                	mov    DWORD PTR [eax],edx
  50b428:	5b                   	pop    ebx
  50b429:	c2 0c 00             	ret    0xc
  50b42c:	3b f3                	cmp    esi,ebx
  50b42e:	74 5b                	je     0x50b48b
  50b430:	8a 46 15             	mov    al,BYTE PTR [esi+0x15]
  50b433:	84 c0                	test   al,al
  50b435:	8b ce                	mov    ecx,esi
  50b437:	75 41                	jne    0x50b47a
  50b439:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50b43c:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b43f:	84 d2                	test   dl,dl
  50b441:	75 1a                	jne    0x50b45d
  50b443:	8b f0                	mov    esi,eax
  50b445:	8b 06                	mov    eax,DWORD PTR [esi]
  50b447:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b44a:	84 d2                	test   dl,dl
  50b44c:	75 2c                	jne    0x50b47a
  50b44e:	8b ff                	mov    edi,edi
  50b450:	8b f0                	mov    esi,eax
  50b452:	8b 06                	mov    eax,DWORD PTR [esi]
  50b454:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b457:	84 d2                	test   dl,dl
  50b459:	74 f5                	je     0x50b450
  50b45b:	eb 1d                	jmp    0x50b47a
  50b45d:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b460:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b463:	84 d2                	test   dl,dl
  50b465:	75 11                	jne    0x50b478
  50b467:	3b 70 08             	cmp    esi,DWORD PTR [eax+0x8]
  50b46a:	75 0c                	jne    0x50b478
  50b46c:	8b f0                	mov    esi,eax
  50b46e:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50b471:	8a 50 15             	mov    dl,BYTE PTR [eax+0x15]
  50b474:	84 d2                	test   dl,dl
  50b476:	74 ef                	je     0x50b467
  50b478:	8b f0                	mov    esi,eax
  50b47a:	51                   	push   ecx
  50b47b:	8d 44 24 18          	lea    eax,[esp+0x18]
  50b47f:	50                   	push   eax
  50b480:	8b cf                	mov    ecx,edi
  50b482:	e8 d9 f7 ff ff       	call   0x50ac60
  50b487:	3b f3                	cmp    esi,ebx
  50b489:	75 a5                	jne    0x50b430
  50b48b:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  50b48f:	5f                   	pop    edi
  50b490:	89 30                	mov    DWORD PTR [eax],esi
  50b492:	5e                   	pop    esi
  50b493:	5b                   	pop    ebx
  50b494:	c2 0c 00             	ret    0xc
  50b497:	cc                   	int3
  50b498:	cc                   	int3
  50b499:	cc                   	int3
  50b49a:	cc                   	int3
  50b49b:	cc                   	int3
  50b49c:	cc                   	int3
  50b49d:	cc                   	int3
  50b49e:	cc                   	int3
  50b49f:	cc                   	int3
  50b4a0:	55                   	push   ebp
  50b4a1:	8b ec                	mov    ebp,esp
  50b4a3:	6a ff                	push   0xffffffff
  50b4a5:	68 e0 df 86 00       	push   0x86dfe0
  50b4aa:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50b4b0:	50                   	push   eax
  50b4b1:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50b4b8:	83 ec 10             	sub    esp,0x10
  50b4bb:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  50b4be:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50b4c1:	53                   	push   ebx
  50b4c2:	56                   	push   esi
  50b4c3:	8b f1                	mov    esi,ecx
  50b4c5:	8b 08                	mov    ecx,DWORD PTR [eax]
  50b4c7:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b4ca:	85 c0                	test   eax,eax
  50b4cc:	57                   	push   edi
  50b4cd:	89 65 f0             	mov    DWORD PTR [ebp-0x10],esp
  50b4d0:	89 75 ec             	mov    DWORD PTR [ebp-0x14],esi
  50b4d3:	89 4d e4             	mov    DWORD PTR [ebp-0x1c],ecx
  50b4d6:	89 55 e8             	mov    DWORD PTR [ebp-0x18],edx
  50b4d9:	75 04                	jne    0x50b4df
  50b4db:	33 d2                	xor    edx,edx
  50b4dd:	eb 0d                	jmp    0x50b4ec
  50b4df:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  50b4e2:	2b c8                	sub    ecx,eax
  50b4e4:	c1 f9 03             	sar    ecx,0x3
  50b4e7:	89 4d 10             	mov    DWORD PTR [ebp+0x10],ecx
  50b4ea:	8b d1                	mov    edx,ecx
  50b4ec:	8b 5d 0c             	mov    ebx,DWORD PTR [ebp+0xc]
  50b4ef:	85 db                	test   ebx,ebx
  50b4f1:	0f 84 10 02 00 00    	je     0x50b707
  50b4f7:	85 c0                	test   eax,eax
  50b4f9:	75 04                	jne    0x50b4ff
  50b4fb:	33 c9                	xor    ecx,ecx
  50b4fd:	eb 08                	jmp    0x50b507
  50b4ff:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  50b502:	2b c8                	sub    ecx,eax
  50b504:	c1 f9 03             	sar    ecx,0x3
  50b507:	bf ff ff ff 1f       	mov    edi,0x1fffffff
  50b50c:	2b f9                	sub    edi,ecx
  50b50e:	3b fb                	cmp    edi,ebx
  50b510:	73 07                	jae    0x50b519
  50b512:	8b ce                	mov    ecx,esi
  50b514:	e8 17 fc ff ff       	call   0x50b130
  50b519:	85 c0                	test   eax,eax
  50b51b:	75 04                	jne    0x50b521
  50b51d:	33 c9                	xor    ecx,ecx
  50b51f:	eb 08                	jmp    0x50b529
  50b521:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  50b524:	2b c8                	sub    ecx,eax
  50b526:	c1 f9 03             	sar    ecx,0x3
  50b529:	03 cb                	add    ecx,ebx
  50b52b:	3b d1                	cmp    edx,ecx
  50b52d:	0f 83 27 01 00 00    	jae    0x50b65a
  50b533:	8b ca                	mov    ecx,edx
  50b535:	d1 e9                	shr    ecx,1
  50b537:	bf ff ff ff 1f       	mov    edi,0x1fffffff
  50b53c:	2b f9                	sub    edi,ecx
  50b53e:	3b fa                	cmp    edi,edx
  50b540:	73 09                	jae    0x50b54b
  50b542:	33 ff                	xor    edi,edi
  50b544:	89 7d 10             	mov    DWORD PTR [ebp+0x10],edi
  50b547:	8b d7                	mov    edx,edi
  50b549:	eb 07                	jmp    0x50b552
  50b54b:	03 d1                	add    edx,ecx
  50b54d:	89 55 10             	mov    DWORD PTR [ebp+0x10],edx
  50b550:	33 ff                	xor    edi,edi
  50b552:	3b c7                	cmp    eax,edi
  50b554:	75 04                	jne    0x50b55a
  50b556:	33 c9                	xor    ecx,ecx
  50b558:	eb 08                	jmp    0x50b562
  50b55a:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  50b55d:	2b c8                	sub    ecx,eax
  50b55f:	c1 f9 03             	sar    ecx,0x3
  50b562:	03 cb                	add    ecx,ebx
  50b564:	3b d1                	cmp    edx,ecx
  50b566:	73 17                	jae    0x50b57f
  50b568:	3b c7                	cmp    eax,edi
  50b56a:	75 04                	jne    0x50b570
  50b56c:	33 c9                	xor    ecx,ecx
  50b56e:	eb 08                	jmp    0x50b578
  50b570:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  50b573:	2b c8                	sub    ecx,eax
  50b575:	c1 f9 03             	sar    ecx,0x3
  50b578:	03 cb                	add    ecx,ebx
  50b57a:	89 4d 10             	mov    DWORD PTR [ebp+0x10],ecx
  50b57d:	8b d1                	mov    edx,ecx
  50b57f:	3b d7                	cmp    edx,edi
  50b581:	74 18                	je     0x50b59b
  50b583:	57                   	push   edi
  50b584:	8d 04 d5 00 00 00 00 	lea    eax,[edx*8+0x0]
  50b58b:	50                   	push   eax
  50b58c:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50b591:	e8 3a 74 0c 00       	call   0x5d29d0
  50b596:	89 45 0c             	mov    DWORD PTR [ebp+0xc],eax
  50b599:	eb 03                	jmp    0x50b59e
  50b59b:	89 7d 0c             	mov    DWORD PTR [ebp+0xc],edi
  50b59e:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  50b5a1:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  50b5a4:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b5a7:	51                   	push   ecx
  50b5a8:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  50b5ab:	56                   	push   esi
  50b5ac:	52                   	push   edx
  50b5ad:	51                   	push   ecx
  50b5ae:	50                   	push   eax
  50b5af:	89 7d fc             	mov    DWORD PTR [ebp-0x4],edi
  50b5b2:	e8 59 53 ff ff       	call   0x500910
  50b5b7:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b5ba:	83 c4 14             	add    esp,0x14
  50b5bd:	52                   	push   edx
  50b5be:	8b f8                	mov    edi,eax
  50b5c0:	56                   	push   esi
  50b5c1:	8d 45 e4             	lea    eax,[ebp-0x1c]
  50b5c4:	50                   	push   eax
  50b5c5:	53                   	push   ebx
  50b5c6:	57                   	push   edi
  50b5c7:	e8 54 95 ff ff       	call   0x504b20
  50b5cc:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b5cf:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  50b5d2:	83 c4 14             	add    esp,0x14
  50b5d5:	52                   	push   edx
  50b5d6:	56                   	push   esi
  50b5d7:	8d 04 df             	lea    eax,[edi+ebx*8]
  50b5da:	50                   	push   eax
  50b5db:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  50b5de:	51                   	push   ecx
  50b5df:	50                   	push   eax
  50b5e0:	e8 2b 53 ff ff       	call   0x500910
  50b5e5:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50b5e8:	83 c4 14             	add    esp,0x14
  50b5eb:	85 c9                	test   ecx,ecx
  50b5ed:	c7 45 fc ff ff ff ff 	mov    DWORD PTR [ebp-0x4],0xffffffff
  50b5f4:	75 04                	jne    0x50b5fa
  50b5f6:	33 c0                	xor    eax,eax
  50b5f8:	eb 08                	jmp    0x50b602
  50b5fa:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50b5fd:	2b c1                	sub    eax,ecx
  50b5ff:	c1 f8 03             	sar    eax,0x3
  50b602:	03 d8                	add    ebx,eax
  50b604:	85 c9                	test   ecx,ecx
  50b606:	74 11                	je     0x50b619
  50b608:	8b 56 0c             	mov    edx,DWORD PTR [esi+0xc]
  50b60b:	2b d1                	sub    edx,ecx
  50b60d:	c1 fa 03             	sar    edx,0x3
  50b610:	52                   	push   edx
  50b611:	51                   	push   ecx
  50b612:	8b ce                	mov    ecx,esi
  50b614:	e8 87 4a ff ff       	call   0x5000a0
  50b619:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  50b61c:	8b 4d 10             	mov    ecx,DWORD PTR [ebp+0x10]
  50b61f:	8d 14 c8             	lea    edx,[eax+ecx*8]
  50b622:	8d 0c d8             	lea    ecx,[eax+ebx*8]
  50b625:	89 56 0c             	mov    DWORD PTR [esi+0xc],edx
  50b628:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  50b62b:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50b62e:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  50b631:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50b638:	5f                   	pop    edi
  50b639:	5e                   	pop    esi
  50b63a:	5b                   	pop    ebx
  50b63b:	8b e5                	mov    esp,ebp
  50b63d:	5d                   	pop    ebp
  50b63e:	c2 0c 00             	ret    0xc
  50b641:	8b 55 10             	mov    edx,DWORD PTR [ebp+0x10]
  50b644:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  50b647:	8b 4d ec             	mov    ecx,DWORD PTR [ebp-0x14]
  50b64a:	52                   	push   edx
  50b64b:	50                   	push   eax
  50b64c:	e8 4f 4a ff ff       	call   0x5000a0
  50b651:	6a 00                	push   0x0
  50b653:	6a 00                	push   0x0
  50b655:	e8 56 a0 2b 00       	call   0x7c56b0
  50b65a:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50b65d:	8b 7d 08             	mov    edi,DWORD PTR [ebp+0x8]
  50b660:	8b c8                	mov    ecx,eax
  50b662:	2b cf                	sub    ecx,edi
  50b664:	c1 f9 03             	sar    ecx,0x3
  50b667:	3b cb                	cmp    ecx,ebx
  50b669:	8d 0c dd 00 00 00 00 	lea    ecx,[ebx*8+0x0]
  50b670:	89 4d 08             	mov    DWORD PTR [ebp+0x8],ecx
  50b673:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b676:	52                   	push   edx
  50b677:	89 45 10             	mov    DWORD PTR [ebp+0x10],eax
  50b67a:	56                   	push   esi
  50b67b:	73 5d                	jae    0x50b6da
  50b67d:	03 cf                	add    ecx,edi
  50b67f:	51                   	push   ecx
  50b680:	50                   	push   eax
  50b681:	57                   	push   edi
  50b682:	e8 89 52 ff ff       	call   0x500910
  50b687:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50b68a:	8b d0                	mov    edx,eax
  50b68c:	83 c4 14             	add    esp,0x14
  50b68f:	2b d7                	sub    edx,edi
  50b691:	8d 4d e4             	lea    ecx,[ebp-0x1c]
  50b694:	51                   	push   ecx
  50b695:	c1 fa 03             	sar    edx,0x3
  50b698:	2b da                	sub    ebx,edx
  50b69a:	53                   	push   ebx
  50b69b:	50                   	push   eax
  50b69c:	8b ce                	mov    ecx,esi
  50b69e:	c7 45 fc 02 00 00 00 	mov    DWORD PTR [ebp-0x4],0x2
  50b6a5:	e8 c6 cd ff ff       	call   0x508470
  50b6aa:	8b 5e 08             	mov    ebx,DWORD PTR [esi+0x8]
  50b6ad:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  50b6b0:	03 d8                	add    ebx,eax
  50b6b2:	89 5e 08             	mov    DWORD PTR [esi+0x8],ebx
  50b6b5:	8d 4d e4             	lea    ecx,[ebp-0x1c]
  50b6b8:	8b f3                	mov    esi,ebx
  50b6ba:	51                   	push   ecx
  50b6bb:	2b f0                	sub    esi,eax
  50b6bd:	56                   	push   esi
  50b6be:	57                   	push   edi
  50b6bf:	e8 1c 51 ff ff       	call   0x5007e0
  50b6c4:	83 c4 0c             	add    esp,0xc
  50b6c7:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  50b6ca:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50b6d1:	5f                   	pop    edi
  50b6d2:	5e                   	pop    esi
  50b6d3:	5b                   	pop    ebx
  50b6d4:	8b e5                	mov    esp,ebp
  50b6d6:	5d                   	pop    ebp
  50b6d7:	c2 0c 00             	ret    0xc
  50b6da:	50                   	push   eax
  50b6db:	8b d8                	mov    ebx,eax
  50b6dd:	2b d9                	sub    ebx,ecx
  50b6df:	50                   	push   eax
  50b6e0:	53                   	push   ebx
  50b6e1:	e8 2a 52 ff ff       	call   0x500910
  50b6e6:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  50b6e9:	8b 45 10             	mov    eax,DWORD PTR [ebp+0x10]
  50b6ec:	50                   	push   eax
  50b6ed:	53                   	push   ebx
  50b6ee:	57                   	push   edi
  50b6ef:	e8 bc 93 ff ff       	call   0x504ab0
  50b6f4:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b6f7:	8d 4d e4             	lea    ecx,[ebp-0x1c]
  50b6fa:	51                   	push   ecx
  50b6fb:	03 d7                	add    edx,edi
  50b6fd:	52                   	push   edx
  50b6fe:	57                   	push   edi
  50b6ff:	e8 dc 50 ff ff       	call   0x5007e0
  50b704:	83 c4 2c             	add    esp,0x2c
  50b707:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  50b70a:	5f                   	pop    edi
  50b70b:	5e                   	pop    esi
  50b70c:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50b713:	5b                   	pop    ebx
  50b714:	8b e5                	mov    esp,ebp
  50b716:	5d                   	pop    ebp
  50b717:	c2 0c 00             	ret    0xc
  50b71a:	cc                   	int3
  50b71b:	cc                   	int3
  50b71c:	cc                   	int3
  50b71d:	cc                   	int3
  50b71e:	cc                   	int3
  50b71f:	cc                   	int3
  50b720:	55                   	push   ebp
  50b721:	8b ec                	mov    ebp,esp
  50b723:	6a ff                	push   0xffffffff
  50b725:	68 f0 df 86 00       	push   0x86dff0
  50b72a:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50b730:	50                   	push   eax
  50b731:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50b738:	83 ec 0c             	sub    esp,0xc
  50b73b:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b73e:	81 fa ff ff ff 1f    	cmp    edx,0x1fffffff
  50b744:	53                   	push   ebx
  50b745:	56                   	push   esi
  50b746:	57                   	push   edi
  50b747:	8b f1                	mov    esi,ecx
  50b749:	89 65 f0             	mov    DWORD PTR [ebp-0x10],esp
  50b74c:	89 75 e8             	mov    DWORD PTR [ebp-0x18],esi
  50b74f:	76 05                	jbe    0x50b756
  50b751:	e8 da f9 ff ff       	call   0x50b130
  50b756:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50b759:	33 db                	xor    ebx,ebx
  50b75b:	3b cb                	cmp    ecx,ebx
  50b75d:	75 04                	jne    0x50b763
  50b75f:	33 c0                	xor    eax,eax
  50b761:	eb 08                	jmp    0x50b76b
  50b763:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  50b766:	2b c1                	sub    eax,ecx
  50b768:	c1 f8 03             	sar    eax,0x3
  50b76b:	3b c2                	cmp    eax,edx
  50b76d:	73 7e                	jae    0x50b7ed
  50b76f:	3b d3                	cmp    edx,ebx
  50b771:	74 17                	je     0x50b78a
  50b773:	53                   	push   ebx
  50b774:	8d 04 d5 00 00 00 00 	lea    eax,[edx*8+0x0]
  50b77b:	50                   	push   eax
  50b77c:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50b781:	e8 4a 72 0c 00       	call   0x5d29d0
  50b786:	8b f8                	mov    edi,eax
  50b788:	eb 02                	jmp    0x50b78c
  50b78a:	33 ff                	xor    edi,edi
  50b78c:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b78f:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50b792:	8b 4e 04             	mov    ecx,DWORD PTR [esi+0x4]
  50b795:	52                   	push   edx
  50b796:	56                   	push   esi
  50b797:	57                   	push   edi
  50b798:	50                   	push   eax
  50b799:	51                   	push   ecx
  50b79a:	89 7d ec             	mov    DWORD PTR [ebp-0x14],edi
  50b79d:	89 5d fc             	mov    DWORD PTR [ebp-0x4],ebx
  50b7a0:	e8 cb 93 ff ff       	call   0x504b70
  50b7a5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b7a8:	83 c4 14             	add    esp,0x14
  50b7ab:	3b c3                	cmp    eax,ebx
  50b7ad:	c7 45 fc ff ff ff ff 	mov    DWORD PTR [ebp-0x4],0xffffffff
  50b7b4:	74 08                	je     0x50b7be
  50b7b6:	8b 5e 08             	mov    ebx,DWORD PTR [esi+0x8]
  50b7b9:	2b d8                	sub    ebx,eax
  50b7bb:	c1 fb 03             	sar    ebx,0x3
  50b7be:	85 c0                	test   eax,eax
  50b7c0:	74 19                	je     0x50b7db
  50b7c2:	8b 4e 0c             	mov    ecx,DWORD PTR [esi+0xc]
  50b7c5:	2b c8                	sub    ecx,eax
  50b7c7:	c1 f9 03             	sar    ecx,0x3
  50b7ca:	6a 00                	push   0x0
  50b7cc:	c1 e1 03             	shl    ecx,0x3
  50b7cf:	51                   	push   ecx
  50b7d0:	50                   	push   eax
  50b7d1:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50b7d6:	e8 95 4b 0c 00       	call   0x5d0370
  50b7db:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b7de:	8d 04 d7             	lea    eax,[edi+edx*8]
  50b7e1:	8d 0c df             	lea    ecx,[edi+ebx*8]
  50b7e4:	89 46 0c             	mov    DWORD PTR [esi+0xc],eax
  50b7e7:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  50b7ea:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50b7ed:	8b 4d f4             	mov    ecx,DWORD PTR [ebp-0xc]
  50b7f0:	5f                   	pop    edi
  50b7f1:	5e                   	pop    esi
  50b7f2:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50b7f9:	5b                   	pop    ebx
  50b7fa:	8b e5                	mov    esp,ebp
  50b7fc:	5d                   	pop    ebp
  50b7fd:	c2 04 00             	ret    0x4
  50b800:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  50b803:	8b 45 ec             	mov    eax,DWORD PTR [ebp-0x14]
  50b806:	8b 4d e8             	mov    ecx,DWORD PTR [ebp-0x18]
  50b809:	52                   	push   edx
  50b80a:	50                   	push   eax
  50b80b:	e8 90 48 ff ff       	call   0x5000a0
  50b810:	6a 00                	push   0x0
  50b812:	6a 00                	push   0x0
  50b814:	e8 97 9e 2b 00       	call   0x7c56b0
  50b819:	cc                   	int3
  50b81a:	cc                   	int3
  50b81b:	cc                   	int3
  50b81c:	cc                   	int3
  50b81d:	cc                   	int3
  50b81e:	cc                   	int3
  50b81f:	cc                   	int3
  50b820:	83 ec 08             	sub    esp,0x8
  50b823:	56                   	push   esi
  50b824:	57                   	push   edi
  50b825:	8b f9                	mov    edi,ecx
  50b827:	8b 47 08             	mov    eax,DWORD PTR [edi+0x8]
  50b82a:	85 c0                	test   eax,eax
  50b82c:	75 21                	jne    0x50b84f
  50b82e:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  50b832:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50b835:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  50b839:	50                   	push   eax
  50b83a:	51                   	push   ecx
  50b83b:	6a 01                	push   0x1
  50b83d:	56                   	push   esi
  50b83e:	8b cf                	mov    ecx,edi
  50b840:	e8 fb ed ff ff       	call   0x50a640
  50b845:	5f                   	pop    edi
  50b846:	8b c6                	mov    eax,esi
  50b848:	5e                   	pop    esi
  50b849:	83 c4 08             	add    esp,0x8
  50b84c:	c2 0c 00             	ret    0xc
  50b84f:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50b852:	8b 08                	mov    ecx,DWORD PTR [eax]
  50b854:	8b 74 24 1c          	mov    esi,DWORD PTR [esp+0x1c]
  50b858:	53                   	push   ebx
  50b859:	8b 5c 24 1c          	mov    ebx,DWORD PTR [esp+0x1c]
  50b85d:	3b d9                	cmp    ebx,ecx
  50b85f:	55                   	push   ebp
  50b860:	75 27                	jne    0x50b889
  50b862:	8b 16                	mov    edx,DWORD PTR [esi]
  50b864:	3b 53 0c             	cmp    edx,DWORD PTR [ebx+0xc]
  50b867:	0f 83 fd 00 00 00    	jae    0x50b96a
  50b86d:	56                   	push   esi
  50b86e:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50b872:	53                   	push   ebx
  50b873:	6a 01                	push   0x1
  50b875:	56                   	push   esi
  50b876:	8b cf                	mov    ecx,edi
  50b878:	e8 c3 ed ff ff       	call   0x50a640
  50b87d:	5d                   	pop    ebp
  50b87e:	5b                   	pop    ebx
  50b87f:	5f                   	pop    edi
  50b880:	8b c6                	mov    eax,esi
  50b882:	5e                   	pop    esi
  50b883:	83 c4 08             	add    esp,0x8
  50b886:	c2 0c 00             	ret    0xc
  50b889:	3b d8                	cmp    ebx,eax
  50b88b:	75 2a                	jne    0x50b8b7
  50b88d:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50b890:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  50b893:	3b 0e                	cmp    ecx,DWORD PTR [esi]
  50b895:	0f 83 cf 00 00 00    	jae    0x50b96a
  50b89b:	56                   	push   esi
  50b89c:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50b8a0:	50                   	push   eax
  50b8a1:	6a 00                	push   0x0
  50b8a3:	56                   	push   esi
  50b8a4:	8b cf                	mov    ecx,edi
  50b8a6:	e8 95 ed ff ff       	call   0x50a640
  50b8ab:	5d                   	pop    ebp
  50b8ac:	5b                   	pop    ebx
  50b8ad:	5f                   	pop    edi
  50b8ae:	8b c6                	mov    eax,esi
  50b8b0:	5e                   	pop    esi
  50b8b1:	83 c4 08             	add    esp,0x8
  50b8b4:	c2 0c 00             	ret    0xc
  50b8b7:	8b 2e                	mov    ebp,DWORD PTR [esi]
  50b8b9:	39 6b 0c             	cmp    DWORD PTR [ebx+0xc],ebp
  50b8bc:	76 54                	jbe    0x50b912
  50b8be:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  50b8c2:	89 5c 24 24          	mov    DWORD PTR [esp+0x24],ebx
  50b8c6:	e8 55 4d ff ff       	call   0x500620
  50b8cb:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50b8cf:	39 68 0c             	cmp    DWORD PTR [eax+0xc],ebp
  50b8d2:	73 3b                	jae    0x50b90f
  50b8d4:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50b8d7:	8a 4a 15             	mov    cl,BYTE PTR [edx+0x15]
  50b8da:	56                   	push   esi
  50b8db:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50b8df:	84 c9                	test   cl,cl
  50b8e1:	8b cf                	mov    ecx,edi
  50b8e3:	74 15                	je     0x50b8fa
  50b8e5:	50                   	push   eax
  50b8e6:	6a 00                	push   0x0
  50b8e8:	56                   	push   esi
  50b8e9:	e8 52 ed ff ff       	call   0x50a640
  50b8ee:	5d                   	pop    ebp
  50b8ef:	5b                   	pop    ebx
  50b8f0:	5f                   	pop    edi
  50b8f1:	8b c6                	mov    eax,esi
  50b8f3:	5e                   	pop    esi
  50b8f4:	83 c4 08             	add    esp,0x8
  50b8f7:	c2 0c 00             	ret    0xc
  50b8fa:	53                   	push   ebx
  50b8fb:	6a 01                	push   0x1
  50b8fd:	56                   	push   esi
  50b8fe:	e8 3d ed ff ff       	call   0x50a640
  50b903:	5d                   	pop    ebp
  50b904:	5b                   	pop    ebx
  50b905:	5f                   	pop    edi
  50b906:	8b c6                	mov    eax,esi
  50b908:	5e                   	pop    esi
  50b909:	83 c4 08             	add    esp,0x8
  50b90c:	c2 0c 00             	ret    0xc
  50b90f:	39 6b 0c             	cmp    DWORD PTR [ebx+0xc],ebp
  50b912:	73 56                	jae    0x50b96a
  50b914:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  50b918:	89 5c 24 24          	mov    DWORD PTR [esp+0x24],ebx
  50b91c:	e8 6f 90 ff ff       	call   0x504990
  50b921:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50b925:	3b 47 04             	cmp    eax,DWORD PTR [edi+0x4]
  50b928:	74 05                	je     0x50b92f
  50b92a:	3b 68 0c             	cmp    ebp,DWORD PTR [eax+0xc]
  50b92d:	73 3b                	jae    0x50b96a
  50b92f:	8b 4b 08             	mov    ecx,DWORD PTR [ebx+0x8]
  50b932:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  50b935:	84 d2                	test   dl,dl
  50b937:	56                   	push   esi
  50b938:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50b93c:	8b cf                	mov    ecx,edi
  50b93e:	74 15                	je     0x50b955
  50b940:	53                   	push   ebx
  50b941:	6a 00                	push   0x0
  50b943:	56                   	push   esi
  50b944:	e8 f7 ec ff ff       	call   0x50a640
  50b949:	5d                   	pop    ebp
  50b94a:	5b                   	pop    ebx
  50b94b:	5f                   	pop    edi
  50b94c:	8b c6                	mov    eax,esi
  50b94e:	5e                   	pop    esi
  50b94f:	83 c4 08             	add    esp,0x8
  50b952:	c2 0c 00             	ret    0xc
  50b955:	50                   	push   eax
  50b956:	6a 01                	push   0x1
  50b958:	56                   	push   esi
  50b959:	e8 e2 ec ff ff       	call   0x50a640
  50b95e:	5d                   	pop    ebp
  50b95f:	5b                   	pop    ebx
  50b960:	5f                   	pop    edi
  50b961:	8b c6                	mov    eax,esi
  50b963:	5e                   	pop    esi
  50b964:	83 c4 08             	add    esp,0x8
  50b967:	c2 0c 00             	ret    0xc
  50b96a:	56                   	push   esi
  50b96b:	8d 54 24 14          	lea    edx,[esp+0x14]
  50b96f:	52                   	push   edx
  50b970:	8b cf                	mov    ecx,edi
  50b972:	e8 29 f8 ff ff       	call   0x50b1a0
  50b977:	8b 08                	mov    ecx,DWORD PTR [eax]
  50b979:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  50b97d:	5d                   	pop    ebp
  50b97e:	5b                   	pop    ebx
  50b97f:	5f                   	pop    edi
  50b980:	89 08                	mov    DWORD PTR [eax],ecx
  50b982:	5e                   	pop    esi
  50b983:	83 c4 08             	add    esp,0x8
  50b986:	c2 0c 00             	ret    0xc
  50b989:	cc                   	int3
  50b98a:	cc                   	int3
  50b98b:	cc                   	int3
  50b98c:	cc                   	int3
  50b98d:	cc                   	int3
  50b98e:	cc                   	int3
  50b98f:	cc                   	int3
  50b990:	51                   	push   ecx
  50b991:	56                   	push   esi
  50b992:	8b f1                	mov    esi,ecx
  50b994:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b997:	8b 08                	mov    ecx,DWORD PTR [eax]
  50b999:	57                   	push   edi
  50b99a:	50                   	push   eax
  50b99b:	51                   	push   ecx
  50b99c:	8d 44 24 10          	lea    eax,[esp+0x10]
  50b9a0:	50                   	push   eax
  50b9a1:	8b ce                	mov    ecx,esi
  50b9a3:	e8 b8 f8 ff ff       	call   0x50b260
  50b9a8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50b9ab:	33 ff                	xor    edi,edi
  50b9ad:	3b c7                	cmp    eax,edi
  50b9af:	74 0e                	je     0x50b9bf
  50b9b1:	57                   	push   edi
  50b9b2:	6a 18                	push   0x18
  50b9b4:	50                   	push   eax
  50b9b5:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50b9ba:	e8 b1 49 0c 00       	call   0x5d0370
  50b9bf:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50b9c2:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50b9c5:	5f                   	pop    edi
  50b9c6:	5e                   	pop    esi
  50b9c7:	59                   	pop    ecx
  50b9c8:	c3                   	ret
  50b9c9:	cc                   	int3
  50b9ca:	cc                   	int3
  50b9cb:	cc                   	int3
  50b9cc:	cc                   	int3
  50b9cd:	cc                   	int3
  50b9ce:	cc                   	int3
  50b9cf:	cc                   	int3
  50b9d0:	83 ec 08             	sub    esp,0x8
  50b9d3:	56                   	push   esi
  50b9d4:	57                   	push   edi
  50b9d5:	8b f9                	mov    edi,ecx
  50b9d7:	8b 47 08             	mov    eax,DWORD PTR [edi+0x8]
  50b9da:	85 c0                	test   eax,eax
  50b9dc:	75 21                	jne    0x50b9ff
  50b9de:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  50b9e2:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50b9e5:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  50b9e9:	50                   	push   eax
  50b9ea:	51                   	push   ecx
  50b9eb:	6a 01                	push   0x1
  50b9ed:	56                   	push   esi
  50b9ee:	8b cf                	mov    ecx,edi
  50b9f0:	e8 fb ed ff ff       	call   0x50a7f0
  50b9f5:	5f                   	pop    edi
  50b9f6:	8b c6                	mov    eax,esi
  50b9f8:	5e                   	pop    esi
  50b9f9:	83 c4 08             	add    esp,0x8
  50b9fc:	c2 0c 00             	ret    0xc
  50b9ff:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50ba02:	8b 08                	mov    ecx,DWORD PTR [eax]
  50ba04:	8b 74 24 1c          	mov    esi,DWORD PTR [esp+0x1c]
  50ba08:	53                   	push   ebx
  50ba09:	8b 5c 24 1c          	mov    ebx,DWORD PTR [esp+0x1c]
  50ba0d:	3b d9                	cmp    ebx,ecx
  50ba0f:	55                   	push   ebp
  50ba10:	75 27                	jne    0x50ba39
  50ba12:	8b 16                	mov    edx,DWORD PTR [esi]
  50ba14:	3b 53 0c             	cmp    edx,DWORD PTR [ebx+0xc]
  50ba17:	0f 83 fd 00 00 00    	jae    0x50bb1a
  50ba1d:	56                   	push   esi
  50ba1e:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50ba22:	53                   	push   ebx
  50ba23:	6a 01                	push   0x1
  50ba25:	56                   	push   esi
  50ba26:	8b cf                	mov    ecx,edi
  50ba28:	e8 c3 ed ff ff       	call   0x50a7f0
  50ba2d:	5d                   	pop    ebp
  50ba2e:	5b                   	pop    ebx
  50ba2f:	5f                   	pop    edi
  50ba30:	8b c6                	mov    eax,esi
  50ba32:	5e                   	pop    esi
  50ba33:	83 c4 08             	add    esp,0x8
  50ba36:	c2 0c 00             	ret    0xc
  50ba39:	3b d8                	cmp    ebx,eax
  50ba3b:	75 2a                	jne    0x50ba67
  50ba3d:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50ba40:	8b 48 0c             	mov    ecx,DWORD PTR [eax+0xc]
  50ba43:	3b 0e                	cmp    ecx,DWORD PTR [esi]
  50ba45:	0f 83 cf 00 00 00    	jae    0x50bb1a
  50ba4b:	56                   	push   esi
  50ba4c:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50ba50:	50                   	push   eax
  50ba51:	6a 00                	push   0x0
  50ba53:	56                   	push   esi
  50ba54:	8b cf                	mov    ecx,edi
  50ba56:	e8 95 ed ff ff       	call   0x50a7f0
  50ba5b:	5d                   	pop    ebp
  50ba5c:	5b                   	pop    ebx
  50ba5d:	5f                   	pop    edi
  50ba5e:	8b c6                	mov    eax,esi
  50ba60:	5e                   	pop    esi
  50ba61:	83 c4 08             	add    esp,0x8
  50ba64:	c2 0c 00             	ret    0xc
  50ba67:	8b 2e                	mov    ebp,DWORD PTR [esi]
  50ba69:	39 6b 0c             	cmp    DWORD PTR [ebx+0xc],ebp
  50ba6c:	76 54                	jbe    0x50bac2
  50ba6e:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  50ba72:	89 5c 24 24          	mov    DWORD PTR [esp+0x24],ebx
  50ba76:	e8 05 4c ff ff       	call   0x500680
  50ba7b:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50ba7f:	39 68 0c             	cmp    DWORD PTR [eax+0xc],ebp
  50ba82:	73 3b                	jae    0x50babf
  50ba84:	8b 50 08             	mov    edx,DWORD PTR [eax+0x8]
  50ba87:	8a 4a 15             	mov    cl,BYTE PTR [edx+0x15]
  50ba8a:	56                   	push   esi
  50ba8b:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50ba8f:	84 c9                	test   cl,cl
  50ba91:	8b cf                	mov    ecx,edi
  50ba93:	74 15                	je     0x50baaa
  50ba95:	50                   	push   eax
  50ba96:	6a 00                	push   0x0
  50ba98:	56                   	push   esi
  50ba99:	e8 52 ed ff ff       	call   0x50a7f0
  50ba9e:	5d                   	pop    ebp
  50ba9f:	5b                   	pop    ebx
  50baa0:	5f                   	pop    edi
  50baa1:	8b c6                	mov    eax,esi
  50baa3:	5e                   	pop    esi
  50baa4:	83 c4 08             	add    esp,0x8
  50baa7:	c2 0c 00             	ret    0xc
  50baaa:	53                   	push   ebx
  50baab:	6a 01                	push   0x1
  50baad:	56                   	push   esi
  50baae:	e8 3d ed ff ff       	call   0x50a7f0
  50bab3:	5d                   	pop    ebp
  50bab4:	5b                   	pop    ebx
  50bab5:	5f                   	pop    edi
  50bab6:	8b c6                	mov    eax,esi
  50bab8:	5e                   	pop    esi
  50bab9:	83 c4 08             	add    esp,0x8
  50babc:	c2 0c 00             	ret    0xc
  50babf:	39 6b 0c             	cmp    DWORD PTR [ebx+0xc],ebp
  50bac2:	73 56                	jae    0x50bb1a
  50bac4:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  50bac8:	89 5c 24 24          	mov    DWORD PTR [esp+0x24],ebx
  50bacc:	e8 0f 4c ff ff       	call   0x5006e0
  50bad1:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50bad5:	3b 47 04             	cmp    eax,DWORD PTR [edi+0x4]
  50bad8:	74 05                	je     0x50badf
  50bada:	3b 68 0c             	cmp    ebp,DWORD PTR [eax+0xc]
  50badd:	73 3b                	jae    0x50bb1a
  50badf:	8b 4b 08             	mov    ecx,DWORD PTR [ebx+0x8]
  50bae2:	8a 51 15             	mov    dl,BYTE PTR [ecx+0x15]
  50bae5:	84 d2                	test   dl,dl
  50bae7:	56                   	push   esi
  50bae8:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  50baec:	8b cf                	mov    ecx,edi
  50baee:	74 15                	je     0x50bb05
  50baf0:	53                   	push   ebx
  50baf1:	6a 00                	push   0x0
  50baf3:	56                   	push   esi
  50baf4:	e8 f7 ec ff ff       	call   0x50a7f0
  50baf9:	5d                   	pop    ebp
  50bafa:	5b                   	pop    ebx
  50bafb:	5f                   	pop    edi
  50bafc:	8b c6                	mov    eax,esi
  50bafe:	5e                   	pop    esi
  50baff:	83 c4 08             	add    esp,0x8
  50bb02:	c2 0c 00             	ret    0xc
  50bb05:	50                   	push   eax
  50bb06:	6a 01                	push   0x1
  50bb08:	56                   	push   esi
  50bb09:	e8 e2 ec ff ff       	call   0x50a7f0
  50bb0e:	5d                   	pop    ebp
  50bb0f:	5b                   	pop    ebx
  50bb10:	5f                   	pop    edi
  50bb11:	8b c6                	mov    eax,esi
  50bb13:	5e                   	pop    esi
  50bb14:	83 c4 08             	add    esp,0x8
  50bb17:	c2 0c 00             	ret    0xc
  50bb1a:	56                   	push   esi
  50bb1b:	8d 54 24 14          	lea    edx,[esp+0x14]
  50bb1f:	52                   	push   edx
  50bb20:	8b cf                	mov    ecx,edi
  50bb22:	e8 f9 f7 ff ff       	call   0x50b320
  50bb27:	8b 08                	mov    ecx,DWORD PTR [eax]
  50bb29:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  50bb2d:	5d                   	pop    ebp
  50bb2e:	5b                   	pop    ebx
  50bb2f:	5f                   	pop    edi
  50bb30:	89 08                	mov    DWORD PTR [eax],ecx
  50bb32:	5e                   	pop    esi
  50bb33:	83 c4 08             	add    esp,0x8
  50bb36:	c2 0c 00             	ret    0xc
  50bb39:	cc                   	int3
  50bb3a:	cc                   	int3
  50bb3b:	cc                   	int3
  50bb3c:	cc                   	int3
  50bb3d:	cc                   	int3
  50bb3e:	cc                   	int3
  50bb3f:	cc                   	int3
  50bb40:	51                   	push   ecx
  50bb41:	56                   	push   esi
  50bb42:	8b f1                	mov    esi,ecx
  50bb44:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50bb47:	8b 08                	mov    ecx,DWORD PTR [eax]
  50bb49:	57                   	push   edi
  50bb4a:	50                   	push   eax
  50bb4b:	51                   	push   ecx
  50bb4c:	8d 44 24 10          	lea    eax,[esp+0x10]
  50bb50:	50                   	push   eax
  50bb51:	8b ce                	mov    ecx,esi
  50bb53:	e8 88 f8 ff ff       	call   0x50b3e0
  50bb58:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50bb5b:	33 ff                	xor    edi,edi
  50bb5d:	3b c7                	cmp    eax,edi
  50bb5f:	74 0e                	je     0x50bb6f
  50bb61:	57                   	push   edi
  50bb62:	6a 18                	push   0x18
  50bb64:	50                   	push   eax
  50bb65:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50bb6a:	e8 01 48 0c 00       	call   0x5d0370
  50bb6f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50bb72:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50bb75:	5f                   	pop    edi
  50bb76:	5e                   	pop    esi
  50bb77:	59                   	pop    ecx
  50bb78:	c3                   	ret
  50bb79:	cc                   	int3
  50bb7a:	cc                   	int3
  50bb7b:	cc                   	int3
  50bb7c:	cc                   	int3
  50bb7d:	cc                   	int3
  50bb7e:	cc                   	int3
  50bb7f:	cc                   	int3
  50bb80:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50bb84:	56                   	push   esi
  50bb85:	57                   	push   edi
  50bb86:	8b f9                	mov    edi,ecx
  50bb88:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50bb8b:	85 c9                	test   ecx,ecx
  50bb8d:	74 0c                	je     0x50bb9b
  50bb8f:	8b 47 08             	mov    eax,DWORD PTR [edi+0x8]
  50bb92:	2b c1                	sub    eax,ecx
  50bb94:	c1 f8 03             	sar    eax,0x3
  50bb97:	85 c0                	test   eax,eax
  50bb99:	75 04                	jne    0x50bb9f
  50bb9b:	33 f6                	xor    esi,esi
  50bb9d:	eb 07                	jmp    0x50bba6
  50bb9f:	8b f2                	mov    esi,edx
  50bba1:	2b f1                	sub    esi,ecx
  50bba3:	c1 fe 03             	sar    esi,0x3
  50bba6:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50bbaa:	50                   	push   eax
  50bbab:	6a 01                	push   0x1
  50bbad:	52                   	push   edx
  50bbae:	8b cf                	mov    ecx,edi
  50bbb0:	e8 eb f8 ff ff       	call   0x50b4a0
  50bbb5:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50bbb8:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50bbbc:	8d 14 f1             	lea    edx,[ecx+esi*8]
  50bbbf:	5f                   	pop    edi
  50bbc0:	89 10                	mov    DWORD PTR [eax],edx
  50bbc2:	5e                   	pop    esi
  50bbc3:	c2 0c 00             	ret    0xc
  50bbc6:	cc                   	int3
  50bbc7:	cc                   	int3
  50bbc8:	cc                   	int3
  50bbc9:	cc                   	int3
  50bbca:	cc                   	int3
  50bbcb:	cc                   	int3
  50bbcc:	cc                   	int3
  50bbcd:	cc                   	int3
  50bbce:	cc                   	int3
  50bbcf:	cc                   	int3
  50bbd0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  50bbd4:	56                   	push   esi
  50bbd5:	8b f1                	mov    esi,ecx
  50bbd7:	33 c9                	xor    ecx,ecx
  50bbd9:	3b c1                	cmp    eax,ecx
  50bbdb:	89 4e 04             	mov    DWORD PTR [esi+0x4],ecx
  50bbde:	89 4e 08             	mov    DWORD PTR [esi+0x8],ecx
  50bbe1:	89 4e 0c             	mov    DWORD PTR [esi+0xc],ecx
  50bbe4:	75 06                	jne    0x50bbec
  50bbe6:	32 c0                	xor    al,al
  50bbe8:	5e                   	pop    esi
  50bbe9:	c2 04 00             	ret    0x4
  50bbec:	3d ff ff ff 1f       	cmp    eax,0x1fffffff
  50bbf1:	76 07                	jbe    0x50bbfa
  50bbf3:	8b ce                	mov    ecx,esi
  50bbf5:	e8 36 f5 ff ff       	call   0x50b130
  50bbfa:	57                   	push   edi
  50bbfb:	51                   	push   ecx
  50bbfc:	8d 3c c5 00 00 00 00 	lea    edi,[eax*8+0x0]
  50bc03:	57                   	push   edi
  50bc04:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50bc09:	e8 c2 6d 0c 00       	call   0x5d29d0
  50bc0e:	03 f8                	add    edi,eax
  50bc10:	89 7e 0c             	mov    DWORD PTR [esi+0xc],edi
  50bc13:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50bc16:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  50bc19:	5f                   	pop    edi
  50bc1a:	b0 01                	mov    al,0x1
  50bc1c:	5e                   	pop    esi
  50bc1d:	c2 04 00             	ret    0x4
  50bc20:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50bc23:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  50bc26:	83 ec 08             	sub    esp,0x8
  50bc29:	53                   	push   ebx
  50bc2a:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50bc2d:	84 db                	test   bl,bl
  50bc2f:	56                   	push   esi
  50bc30:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  50bc34:	57                   	push   edi
  50bc35:	75 1e                	jne    0x50bc55
  50bc37:	8b 3e                	mov    edi,DWORD PTR [esi]
  50bc39:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  50bc40:	39 78 0c             	cmp    DWORD PTR [eax+0xc],edi
  50bc43:	73 05                	jae    0x50bc4a
  50bc45:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50bc48:	eb 04                	jmp    0x50bc4e
  50bc4a:	8b d0                	mov    edx,eax
  50bc4c:	8b 00                	mov    eax,DWORD PTR [eax]
  50bc4e:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50bc51:	84 db                	test   bl,bl
  50bc53:	74 eb                	je     0x50bc40
  50bc55:	3b 51 04             	cmp    edx,DWORD PTR [ecx+0x4]
  50bc58:	74 07                	je     0x50bc61
  50bc5a:	8b 06                	mov    eax,DWORD PTR [esi]
  50bc5c:	3b 42 0c             	cmp    eax,DWORD PTR [edx+0xc]
  50bc5f:	73 2c                	jae    0x50bc8d
  50bc61:	8b 06                	mov    eax,DWORD PTR [esi]
  50bc63:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  50bc67:	8d 44 24 0c          	lea    eax,[esp+0xc]
  50bc6b:	50                   	push   eax
  50bc6c:	52                   	push   edx
  50bc6d:	8d 54 24 20          	lea    edx,[esp+0x20]
  50bc71:	52                   	push   edx
  50bc72:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  50bc79:	00 
  50bc7a:	e8 a1 fb ff ff       	call   0x50b820
  50bc7f:	8b 00                	mov    eax,DWORD PTR [eax]
  50bc81:	5f                   	pop    edi
  50bc82:	5e                   	pop    esi
  50bc83:	83 c0 10             	add    eax,0x10
  50bc86:	5b                   	pop    ebx
  50bc87:	83 c4 08             	add    esp,0x8
  50bc8a:	c2 04 00             	ret    0x4
  50bc8d:	5f                   	pop    edi
  50bc8e:	5e                   	pop    esi
  50bc8f:	8d 42 10             	lea    eax,[edx+0x10]
  50bc92:	5b                   	pop    ebx
  50bc93:	83 c4 08             	add    esp,0x8
  50bc96:	c2 04 00             	ret    0x4
  50bc99:	cc                   	int3
  50bc9a:	cc                   	int3
  50bc9b:	cc                   	int3
  50bc9c:	cc                   	int3
  50bc9d:	cc                   	int3
  50bc9e:	cc                   	int3
  50bc9f:	cc                   	int3
  50bca0:	51                   	push   ecx
  50bca1:	56                   	push   esi
  50bca2:	8b f1                	mov    esi,ecx
  50bca4:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50bca7:	8b 08                	mov    ecx,DWORD PTR [eax]
  50bca9:	57                   	push   edi
  50bcaa:	50                   	push   eax
  50bcab:	51                   	push   ecx
  50bcac:	8d 44 24 10          	lea    eax,[esp+0x10]
  50bcb0:	50                   	push   eax
  50bcb1:	8b ce                	mov    ecx,esi
  50bcb3:	e8 a8 f5 ff ff       	call   0x50b260
  50bcb8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50bcbb:	33 ff                	xor    edi,edi
  50bcbd:	3b c7                	cmp    eax,edi
  50bcbf:	74 0e                	je     0x50bccf
  50bcc1:	57                   	push   edi
  50bcc2:	6a 18                	push   0x18
  50bcc4:	50                   	push   eax
  50bcc5:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50bcca:	e8 a1 46 0c 00       	call   0x5d0370
  50bccf:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50bcd2:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50bcd5:	5f                   	pop    edi
  50bcd6:	5e                   	pop    esi
  50bcd7:	59                   	pop    ecx
  50bcd8:	c3                   	ret
  50bcd9:	cc                   	int3
  50bcda:	cc                   	int3
  50bcdb:	cc                   	int3
  50bcdc:	cc                   	int3
  50bcdd:	cc                   	int3
  50bcde:	cc                   	int3
  50bcdf:	cc                   	int3
  50bce0:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  50bce3:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  50bce6:	83 ec 08             	sub    esp,0x8
  50bce9:	53                   	push   ebx
  50bcea:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50bced:	84 db                	test   bl,bl
  50bcef:	56                   	push   esi
  50bcf0:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  50bcf4:	57                   	push   edi
  50bcf5:	75 1e                	jne    0x50bd15
  50bcf7:	8b 3e                	mov    edi,DWORD PTR [esi]
  50bcf9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  50bd00:	39 78 0c             	cmp    DWORD PTR [eax+0xc],edi
  50bd03:	73 05                	jae    0x50bd0a
  50bd05:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  50bd08:	eb 04                	jmp    0x50bd0e
  50bd0a:	8b d0                	mov    edx,eax
  50bd0c:	8b 00                	mov    eax,DWORD PTR [eax]
  50bd0e:	8a 58 15             	mov    bl,BYTE PTR [eax+0x15]
  50bd11:	84 db                	test   bl,bl
  50bd13:	74 eb                	je     0x50bd00
  50bd15:	3b 51 04             	cmp    edx,DWORD PTR [ecx+0x4]
  50bd18:	74 07                	je     0x50bd21
  50bd1a:	8b 06                	mov    eax,DWORD PTR [esi]
  50bd1c:	3b 42 0c             	cmp    eax,DWORD PTR [edx+0xc]
  50bd1f:	73 2c                	jae    0x50bd4d
  50bd21:	8b 06                	mov    eax,DWORD PTR [esi]
  50bd23:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  50bd27:	8d 44 24 0c          	lea    eax,[esp+0xc]
  50bd2b:	50                   	push   eax
  50bd2c:	52                   	push   edx
  50bd2d:	8d 54 24 20          	lea    edx,[esp+0x20]
  50bd31:	52                   	push   edx
  50bd32:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  50bd39:	00 
  50bd3a:	e8 91 fc ff ff       	call   0x50b9d0
  50bd3f:	8b 00                	mov    eax,DWORD PTR [eax]
  50bd41:	5f                   	pop    edi
  50bd42:	5e                   	pop    esi
  50bd43:	83 c0 10             	add    eax,0x10
  50bd46:	5b                   	pop    ebx
  50bd47:	83 c4 08             	add    esp,0x8
  50bd4a:	c2 04 00             	ret    0x4
  50bd4d:	5f                   	pop    edi
  50bd4e:	5e                   	pop    esi
  50bd4f:	8d 42 10             	lea    eax,[edx+0x10]
  50bd52:	5b                   	pop    ebx
  50bd53:	83 c4 08             	add    esp,0x8
  50bd56:	c2 04 00             	ret    0x4
  50bd59:	cc                   	int3
  50bd5a:	cc                   	int3
  50bd5b:	cc                   	int3
  50bd5c:	cc                   	int3
  50bd5d:	cc                   	int3
  50bd5e:	cc                   	int3
  50bd5f:	cc                   	int3
  50bd60:	51                   	push   ecx
  50bd61:	56                   	push   esi
  50bd62:	8b f1                	mov    esi,ecx
  50bd64:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50bd67:	8b 08                	mov    ecx,DWORD PTR [eax]
  50bd69:	57                   	push   edi
  50bd6a:	50                   	push   eax
  50bd6b:	51                   	push   ecx
  50bd6c:	8d 44 24 10          	lea    eax,[esp+0x10]
  50bd70:	50                   	push   eax
  50bd71:	8b ce                	mov    ecx,esi
  50bd73:	e8 68 f6 ff ff       	call   0x50b3e0
  50bd78:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50bd7b:	33 ff                	xor    edi,edi
  50bd7d:	3b c7                	cmp    eax,edi
  50bd7f:	74 0e                	je     0x50bd8f
  50bd81:	57                   	push   edi
  50bd82:	6a 18                	push   0x18
  50bd84:	50                   	push   eax
  50bd85:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50bd8a:	e8 e1 45 0c 00       	call   0x5d0370
  50bd8f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50bd92:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50bd95:	5f                   	pop    edi
  50bd96:	5e                   	pop    esi
  50bd97:	59                   	pop    ecx
  50bd98:	c3                   	ret
  50bd99:	cc                   	int3
  50bd9a:	cc                   	int3
  50bd9b:	cc                   	int3
  50bd9c:	cc                   	int3
  50bd9d:	cc                   	int3
  50bd9e:	cc                   	int3
  50bd9f:	cc                   	int3
  50bda0:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  50bda4:	56                   	push   esi
  50bda5:	57                   	push   edi
  50bda6:	8b f9                	mov    edi,ecx
  50bda8:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50bdab:	85 c9                	test   ecx,ecx
  50bdad:	74 0c                	je     0x50bdbb
  50bdaf:	8b 47 08             	mov    eax,DWORD PTR [edi+0x8]
  50bdb2:	2b c1                	sub    eax,ecx
  50bdb4:	c1 f8 03             	sar    eax,0x3
  50bdb7:	85 c0                	test   eax,eax
  50bdb9:	75 04                	jne    0x50bdbf
  50bdbb:	33 f6                	xor    esi,esi
  50bdbd:	eb 07                	jmp    0x50bdc6
  50bdbf:	8b f2                	mov    esi,edx
  50bdc1:	2b f1                	sub    esi,ecx
  50bdc3:	c1 fe 03             	sar    esi,0x3
  50bdc6:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  50bdca:	50                   	push   eax
  50bdcb:	6a 01                	push   0x1
  50bdcd:	52                   	push   edx
  50bdce:	8b cf                	mov    ecx,edi
  50bdd0:	e8 cb f6 ff ff       	call   0x50b4a0
  50bdd5:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  50bdd8:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50bddc:	8d 14 f1             	lea    edx,[ecx+esi*8]
  50bddf:	5f                   	pop    edi
  50bde0:	89 10                	mov    DWORD PTR [eax],edx
  50bde2:	5e                   	pop    esi
  50bde3:	c2 0c 00             	ret    0xc
  50bde6:	cc                   	int3
  50bde7:	cc                   	int3
  50bde8:	cc                   	int3
  50bde9:	cc                   	int3
  50bdea:	cc                   	int3
  50bdeb:	cc                   	int3
  50bdec:	cc                   	int3
  50bded:	cc                   	int3
  50bdee:	cc                   	int3
  50bdef:	cc                   	int3
  50bdf0:	8b c1                	mov    eax,ecx
  50bdf2:	33 c9                	xor    ecx,ecx
  50bdf4:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50bdf7:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50bdfa:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  50bdfd:	c3                   	ret
  50bdfe:	cc                   	int3
  50bdff:	cc                   	int3
  50be00:	51                   	push   ecx
  50be01:	56                   	push   esi
  50be02:	8b f1                	mov    esi,ecx
  50be04:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50be07:	8b 08                	mov    ecx,DWORD PTR [eax]
  50be09:	57                   	push   edi
  50be0a:	50                   	push   eax
  50be0b:	51                   	push   ecx
  50be0c:	8d 44 24 10          	lea    eax,[esp+0x10]
  50be10:	50                   	push   eax
  50be11:	8b ce                	mov    ecx,esi
  50be13:	e8 48 f4 ff ff       	call   0x50b260
  50be18:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50be1b:	33 ff                	xor    edi,edi
  50be1d:	3b c7                	cmp    eax,edi
  50be1f:	74 0e                	je     0x50be2f
  50be21:	57                   	push   edi
  50be22:	6a 18                	push   0x18
  50be24:	50                   	push   eax
  50be25:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50be2a:	e8 41 45 0c 00       	call   0x5d0370
  50be2f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50be32:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50be35:	5f                   	pop    edi
  50be36:	5e                   	pop    esi
  50be37:	59                   	pop    ecx
  50be38:	c3                   	ret
  50be39:	cc                   	int3
  50be3a:	cc                   	int3
  50be3b:	cc                   	int3
  50be3c:	cc                   	int3
  50be3d:	cc                   	int3
  50be3e:	cc                   	int3
  50be3f:	cc                   	int3
  50be40:	51                   	push   ecx
  50be41:	56                   	push   esi
  50be42:	8b f1                	mov    esi,ecx
  50be44:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50be47:	8b 08                	mov    ecx,DWORD PTR [eax]
  50be49:	57                   	push   edi
  50be4a:	50                   	push   eax
  50be4b:	51                   	push   ecx
  50be4c:	8d 44 24 10          	lea    eax,[esp+0x10]
  50be50:	50                   	push   eax
  50be51:	8b ce                	mov    ecx,esi
  50be53:	e8 88 f5 ff ff       	call   0x50b3e0
  50be58:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50be5b:	33 ff                	xor    edi,edi
  50be5d:	3b c7                	cmp    eax,edi
  50be5f:	74 0e                	je     0x50be6f
  50be61:	57                   	push   edi
  50be62:	6a 18                	push   0x18
  50be64:	50                   	push   eax
  50be65:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50be6a:	e8 01 45 0c 00       	call   0x5d0370
  50be6f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50be72:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50be75:	5f                   	pop    edi
  50be76:	5e                   	pop    esi
  50be77:	59                   	pop    ecx
  50be78:	c3                   	ret
  50be79:	cc                   	int3
  50be7a:	cc                   	int3
  50be7b:	cc                   	int3
  50be7c:	cc                   	int3
  50be7d:	cc                   	int3
  50be7e:	cc                   	int3
  50be7f:	cc                   	int3
  50be80:	83 ec 08             	sub    esp,0x8
  50be83:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50be87:	56                   	push   esi
  50be88:	8b f1                	mov    esi,ecx
  50be8a:	8b 08                	mov    ecx,DWORD PTR [eax]
  50be8c:	6a 00                	push   0x0
  50be8e:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  50be92:	8b 86 a0 03 00 00    	mov    eax,DWORD PTR [esi+0x3a0]
  50be98:	8d 54 24 08          	lea    edx,[esp+0x8]
  50be9c:	52                   	push   edx
  50be9d:	50                   	push   eax
  50be9e:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  50bea2:	8b 8e 9c 03 00 00    	mov    ecx,DWORD PTR [esi+0x39c]
  50bea8:	51                   	push   ecx
  50bea9:	8d 44 24 20          	lea    eax,[esp+0x20]
  50bead:	50                   	push   eax
  50beae:	e8 5d c6 ff ff       	call   0x508510
  50beb3:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50beb7:	83 c4 14             	add    esp,0x14
  50beba:	8d 54 24 04          	lea    edx,[esp+0x4]
  50bebe:	52                   	push   edx
  50bebf:	6a 01                	push   0x1
  50bec1:	8d 8e 98 03 00 00    	lea    ecx,[esi+0x398]
  50bec7:	50                   	push   eax
  50bec8:	e8 d3 f5 ff ff       	call   0x50b4a0
  50becd:	5e                   	pop    esi
  50bece:	83 c4 08             	add    esp,0x8
  50bed1:	c2 04 00             	ret    0x4
  50bed4:	cc                   	int3
  50bed5:	cc                   	int3
  50bed6:	cc                   	int3
  50bed7:	cc                   	int3
  50bed8:	cc                   	int3
  50bed9:	cc                   	int3
  50beda:	cc                   	int3
  50bedb:	cc                   	int3
  50bedc:	cc                   	int3
  50bedd:	cc                   	int3
  50bede:	cc                   	int3
  50bedf:	cc                   	int3
  50bee0:	8b c1                	mov    eax,ecx
  50bee2:	33 c9                	xor    ecx,ecx
  50bee4:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  50bee7:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  50beea:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  50beed:	c3                   	ret
  50beee:	cc                   	int3
  50beef:	cc                   	int3
  50bef0:	6a ff                	push   0xffffffff
  50bef2:	68 12 e0 86 00       	push   0x86e012
  50bef7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50befd:	50                   	push   eax
  50befe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50bf05:	51                   	push   ecx
  50bf06:	53                   	push   ebx
  50bf07:	8b 5c 24 18          	mov    ebx,DWORD PTR [esp+0x18]
  50bf0b:	56                   	push   esi
  50bf0c:	57                   	push   edi
  50bf0d:	53                   	push   ebx
  50bf0e:	8b f1                	mov    esi,ecx
  50bf10:	e8 bb 69 f4 ff       	call   0x4528d0
  50bf15:	83 c4 04             	add    esp,0x4
  50bf18:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  50bf1c:	8d 44 24 20          	lea    eax,[esp+0x20]
  50bf20:	50                   	push   eax
  50bf21:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  50bf25:	8d be 60 03 00 00    	lea    edi,[esi+0x360]
  50bf2b:	51                   	push   ecx
  50bf2c:	8b cf                	mov    ecx,edi
  50bf2e:	e8 bd c2 ff ff       	call   0x5081f0
  50bf33:	8b b6 64 03 00 00    	mov    esi,DWORD PTR [esi+0x364]
  50bf39:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50bf3d:	3b c6                	cmp    eax,esi
  50bf3f:	74 17                	je     0x50bf58
  50bf41:	8b 40 10             	mov    eax,DWORD PTR [eax+0x10]
  50bf44:	5f                   	pop    edi
  50bf45:	5e                   	pop    esi
  50bf46:	5b                   	pop    ebx
  50bf47:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  50bf4b:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50bf52:	83 c4 10             	add    esp,0x10
  50bf55:	c2 04 00             	ret    0x4
  50bf58:	33 f6                	xor    esi,esi
  50bf5a:	56                   	push   esi
  50bf5b:	68 a0 00 00 00       	push   0xa0
  50bf60:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50bf65:	e8 66 6a 0c 00       	call   0x5d29d0
  50bf6a:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  50bf6e:	3b c6                	cmp    eax,esi
  50bf70:	89 74 24 18          	mov    DWORD PTR [esp+0x18],esi
  50bf74:	74 0a                	je     0x50bf80
  50bf76:	53                   	push   ebx
  50bf77:	8b c8                	mov    ecx,eax
  50bf79:	e8 72 7b ff ff       	call   0x503af0
  50bf7e:	8b f0                	mov    esi,eax
  50bf80:	8d 54 24 20          	lea    edx,[esp+0x20]
  50bf84:	52                   	push   edx
  50bf85:	8b cf                	mov    ecx,edi
  50bf87:	c7 44 24 1c ff ff ff 	mov    DWORD PTR [esp+0x1c],0xffffffff
  50bf8e:	ff 
  50bf8f:	e8 8c fc ff ff       	call   0x50bc20
  50bf94:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  50bf98:	89 30                	mov    DWORD PTR [eax],esi
  50bf9a:	5f                   	pop    edi
  50bf9b:	8b c6                	mov    eax,esi
  50bf9d:	5e                   	pop    esi
  50bf9e:	5b                   	pop    ebx
  50bf9f:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50bfa6:	83 c4 10             	add    esp,0x10
  50bfa9:	c2 04 00             	ret    0x4
  50bfac:	cc                   	int3
  50bfad:	cc                   	int3
  50bfae:	cc                   	int3
  50bfaf:	cc                   	int3
  50bfb0:	6a ff                	push   0xffffffff
  50bfb2:	68 2f e0 86 00       	push   0x86e02f
  50bfb7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50bfbd:	50                   	push   eax
  50bfbe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50bfc5:	51                   	push   ecx
  50bfc6:	53                   	push   ebx
  50bfc7:	8b 5c 24 18          	mov    ebx,DWORD PTR [esp+0x18]
  50bfcb:	56                   	push   esi
  50bfcc:	57                   	push   edi
  50bfcd:	53                   	push   ebx
  50bfce:	8b f1                	mov    esi,ecx
  50bfd0:	e8 fb 68 f4 ff       	call   0x4528d0
  50bfd5:	83 c4 04             	add    esp,0x4
  50bfd8:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  50bfdc:	8d 44 24 20          	lea    eax,[esp+0x20]
  50bfe0:	50                   	push   eax
  50bfe1:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  50bfe5:	8d be 6c 03 00 00    	lea    edi,[esi+0x36c]
  50bfeb:	51                   	push   ecx
  50bfec:	8b cf                	mov    ecx,edi
  50bfee:	e8 6d c2 ff ff       	call   0x508260
  50bff3:	8b b6 70 03 00 00    	mov    esi,DWORD PTR [esi+0x370]
  50bff9:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  50bffd:	3b c6                	cmp    eax,esi
  50bfff:	74 17                	je     0x50c018
  50c001:	8b 40 10             	mov    eax,DWORD PTR [eax+0x10]
  50c004:	5f                   	pop    edi
  50c005:	5e                   	pop    esi
  50c006:	5b                   	pop    ebx
  50c007:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  50c00b:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c012:	83 c4 10             	add    esp,0x10
  50c015:	c2 04 00             	ret    0x4
  50c018:	6a 00                	push   0x0
  50c01a:	6a 14                	push   0x14
  50c01c:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50c021:	e8 aa 69 0c 00       	call   0x5d29d0
  50c026:	8b f0                	mov    esi,eax
  50c028:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  50c02c:	85 f6                	test   esi,esi
  50c02e:	c7 44 24 18 00 00 00 	mov    DWORD PTR [esp+0x18],0x0
  50c035:	00 
  50c036:	74 0e                	je     0x50c046
  50c038:	6a 00                	push   0x0
  50c03a:	6a 00                	push   0x0
  50c03c:	53                   	push   ebx
  50c03d:	8b ce                	mov    ecx,esi
  50c03f:	e8 ec 15 ff ff       	call   0x4fd630
  50c044:	eb 02                	jmp    0x50c048
  50c046:	33 f6                	xor    esi,esi
  50c048:	8d 54 24 20          	lea    edx,[esp+0x20]
  50c04c:	52                   	push   edx
  50c04d:	8b cf                	mov    ecx,edi
  50c04f:	c7 44 24 1c ff ff ff 	mov    DWORD PTR [esp+0x1c],0xffffffff
  50c056:	ff 
  50c057:	e8 84 fc ff ff       	call   0x50bce0
  50c05c:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  50c060:	89 30                	mov    DWORD PTR [eax],esi
  50c062:	5f                   	pop    edi
  50c063:	8b c6                	mov    eax,esi
  50c065:	5e                   	pop    esi
  50c066:	5b                   	pop    ebx
  50c067:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c06e:	83 c4 10             	add    esp,0x10
  50c071:	c2 04 00             	ret    0x4
  50c074:	cc                   	int3
  50c075:	cc                   	int3
  50c076:	cc                   	int3
  50c077:	cc                   	int3
  50c078:	cc                   	int3
  50c079:	cc                   	int3
  50c07a:	cc                   	int3
  50c07b:	cc                   	int3
  50c07c:	cc                   	int3
  50c07d:	cc                   	int3
  50c07e:	cc                   	int3
  50c07f:	cc                   	int3
  50c080:	56                   	push   esi
  50c081:	8b f1                	mov    esi,ecx
  50c083:	e8 68 87 ff ff       	call   0x5047f0
  50c088:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50c08b:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  50c08f:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c092:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50c095:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c098:	89 00                	mov    DWORD PTR [eax],eax
  50c09a:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c09d:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  50c0a0:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  50c0a7:	8b c6                	mov    eax,esi
  50c0a9:	5e                   	pop    esi
  50c0aa:	c3                   	ret
  50c0ab:	cc                   	int3
  50c0ac:	cc                   	int3
  50c0ad:	cc                   	int3
  50c0ae:	cc                   	int3
  50c0af:	cc                   	int3
  50c0b0:	56                   	push   esi
  50c0b1:	8b f1                	mov    esi,ecx
  50c0b3:	e8 38 88 ff ff       	call   0x5048f0
  50c0b8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50c0bb:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  50c0bf:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c0c2:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50c0c5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c0c8:	89 00                	mov    DWORD PTR [eax],eax
  50c0ca:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c0cd:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  50c0d0:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  50c0d7:	8b c6                	mov    eax,esi
  50c0d9:	5e                   	pop    esi
  50c0da:	c3                   	ret
  50c0db:	cc                   	int3
  50c0dc:	cc                   	int3
  50c0dd:	cc                   	int3
  50c0de:	cc                   	int3
  50c0df:	cc                   	int3
  50c0e0:	51                   	push   ecx
  50c0e1:	56                   	push   esi
  50c0e2:	8b f1                	mov    esi,ecx
  50c0e4:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c0e7:	8b 08                	mov    ecx,DWORD PTR [eax]
  50c0e9:	57                   	push   edi
  50c0ea:	50                   	push   eax
  50c0eb:	51                   	push   ecx
  50c0ec:	8d 44 24 10          	lea    eax,[esp+0x10]
  50c0f0:	50                   	push   eax
  50c0f1:	8b ce                	mov    ecx,esi
  50c0f3:	e8 68 f1 ff ff       	call   0x50b260
  50c0f8:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c0fb:	33 ff                	xor    edi,edi
  50c0fd:	3b c7                	cmp    eax,edi
  50c0ff:	74 0e                	je     0x50c10f
  50c101:	57                   	push   edi
  50c102:	6a 18                	push   0x18
  50c104:	50                   	push   eax
  50c105:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50c10a:	e8 61 42 0c 00       	call   0x5d0370
  50c10f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50c112:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50c115:	5f                   	pop    edi
  50c116:	5e                   	pop    esi
  50c117:	59                   	pop    ecx
  50c118:	c3                   	ret
  50c119:	cc                   	int3
  50c11a:	cc                   	int3
  50c11b:	cc                   	int3
  50c11c:	cc                   	int3
  50c11d:	cc                   	int3
  50c11e:	cc                   	int3
  50c11f:	cc                   	int3
  50c120:	51                   	push   ecx
  50c121:	56                   	push   esi
  50c122:	8b f1                	mov    esi,ecx
  50c124:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c127:	8b 08                	mov    ecx,DWORD PTR [eax]
  50c129:	57                   	push   edi
  50c12a:	50                   	push   eax
  50c12b:	51                   	push   ecx
  50c12c:	8d 44 24 10          	lea    eax,[esp+0x10]
  50c130:	50                   	push   eax
  50c131:	8b ce                	mov    ecx,esi
  50c133:	e8 a8 f2 ff ff       	call   0x50b3e0
  50c138:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c13b:	33 ff                	xor    edi,edi
  50c13d:	3b c7                	cmp    eax,edi
  50c13f:	74 0e                	je     0x50c14f
  50c141:	57                   	push   edi
  50c142:	6a 18                	push   0x18
  50c144:	50                   	push   eax
  50c145:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50c14a:	e8 21 42 0c 00       	call   0x5d0370
  50c14f:	89 7e 04             	mov    DWORD PTR [esi+0x4],edi
  50c152:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
  50c155:	5f                   	pop    edi
  50c156:	5e                   	pop    esi
  50c157:	59                   	pop    ecx
  50c158:	c3                   	ret
  50c159:	cc                   	int3
  50c15a:	cc                   	int3
  50c15b:	cc                   	int3
  50c15c:	cc                   	int3
  50c15d:	cc                   	int3
  50c15e:	cc                   	int3
  50c15f:	cc                   	int3
  50c160:	6a ff                	push   0xffffffff
  50c162:	68 4e e0 86 00       	push   0x86e04e
  50c167:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50c16d:	50                   	push   eax
  50c16e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50c175:	51                   	push   ecx
  50c176:	53                   	push   ebx
  50c177:	56                   	push   esi
  50c178:	8b f1                	mov    esi,ecx
  50c17a:	57                   	push   edi
  50c17b:	33 ff                	xor    edi,edi
  50c17d:	8d 86 80 00 00 00    	lea    eax,[esi+0x80]
  50c183:	c7 46 08 01 00 00 00 	mov    DWORD PTR [esi+0x8],0x1
  50c18a:	89 7e 0c             	mov    DWORD PTR [esi+0xc],edi
  50c18d:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  50c191:	89 00                	mov    DWORD PTR [eax],eax
  50c193:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50c196:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  50c19a:	50                   	push   eax
  50c19b:	b9 c0 66 91 00       	mov    ecx,0x9166c0
  50c1a0:	89 7c 24 1c          	mov    DWORD PTR [esp+0x1c],edi
  50c1a4:	e8 47 fd ff ff       	call   0x50bef0
  50c1a9:	89 46 7c             	mov    DWORD PTR [esi+0x7c],eax
  50c1ac:	89 7e 10             	mov    DWORD PTR [esi+0x10],edi
  50c1af:	89 7e 14             	mov    DWORD PTR [esi+0x14],edi
  50c1b2:	bb 00 00 80 3f       	mov    ebx,0x3f800000
  50c1b7:	68 e8 29 8f 00       	push   0x8f29e8
  50c1bc:	68 00 00 00 4f       	push   0x4f000000
  50c1c1:	89 5e 20             	mov    DWORD PTR [esi+0x20],ebx
  50c1c4:	89 7e 24             	mov    DWORD PTR [esi+0x24],edi
  50c1c7:	89 7e 28             	mov    DWORD PTR [esi+0x28],edi
  50c1ca:	89 7e 2c             	mov    DWORD PTR [esi+0x2c],edi
  50c1cd:	89 7e 30             	mov    DWORD PTR [esi+0x30],edi
  50c1d0:	89 5e 34             	mov    DWORD PTR [esi+0x34],ebx
  50c1d3:	89 7e 38             	mov    DWORD PTR [esi+0x38],edi
  50c1d6:	89 7e 3c             	mov    DWORD PTR [esi+0x3c],edi
  50c1d9:	89 7e 40             	mov    DWORD PTR [esi+0x40],edi
  50c1dc:	89 7e 44             	mov    DWORD PTR [esi+0x44],edi
  50c1df:	89 5e 48             	mov    DWORD PTR [esi+0x48],ebx
  50c1e2:	89 7e 4c             	mov    DWORD PTR [esi+0x4c],edi
  50c1e5:	89 7e 50             	mov    DWORD PTR [esi+0x50],edi
  50c1e8:	89 7e 54             	mov    DWORD PTR [esi+0x54],edi
  50c1eb:	89 7e 58             	mov    DWORD PTR [esi+0x58],edi
  50c1ee:	89 5e 5c             	mov    DWORD PTR [esi+0x5c],ebx
  50c1f1:	e8 ea 17 f5 ff       	call   0x45d9e0
  50c1f6:	83 c4 08             	add    esp,0x8
  50c1f9:	e8 82 89 2b 00       	call   0x7c4b80
  50c1fe:	8b 56 7c             	mov    edx,DWORD PTR [esi+0x7c]
  50c201:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  50c204:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  50c208:	8b 48 18             	mov    ecx,DWORD PTR [eax+0x18]
  50c20b:	81 e1 00 00 ff ff    	and    ecx,0xffff0000
  50c211:	89 4e 18             	mov    DWORD PTR [esi+0x18],ecx
  50c214:	89 7e 70             	mov    DWORD PTR [esi+0x70],edi
  50c217:	89 5e 74             	mov    DWORD PTR [esi+0x74],ebx
  50c21a:	89 86 8c 00 00 00    	mov    DWORD PTR [esi+0x8c],eax
  50c220:	89 be 88 00 00 00    	mov    DWORD PTR [esi+0x88],edi
  50c226:	66 89 7e 1c          	mov    WORD PTR [esi+0x1c],di
  50c22a:	8b 42 08             	mov    eax,DWORD PTR [edx+0x8]
  50c22d:	66 8b 88 9c 00 00 00 	mov    cx,WORD PTR [eax+0x9c]
  50c234:	89 7e 78             	mov    DWORD PTR [esi+0x78],edi
  50c237:	66 83 c1 02          	add    cx,0x2
  50c23b:	66 89 4e 1e          	mov    WORD PTR [esi+0x1e],cx
  50c23f:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  50c243:	5f                   	pop    edi
  50c244:	8b c6                	mov    eax,esi
  50c246:	5e                   	pop    esi
  50c247:	5b                   	pop    ebx
  50c248:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c24f:	83 c4 10             	add    esp,0x10
  50c252:	c2 08 00             	ret    0x8
  50c255:	cc                   	int3
  50c256:	cc                   	int3
  50c257:	cc                   	int3
  50c258:	cc                   	int3
  50c259:	cc                   	int3
  50c25a:	cc                   	int3
  50c25b:	cc                   	int3
  50c25c:	cc                   	int3
  50c25d:	cc                   	int3
  50c25e:	cc                   	int3
  50c25f:	cc                   	int3
  50c260:	6a ff                	push   0xffffffff
  50c262:	68 73 e0 86 00       	push   0x86e073
  50c267:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50c26d:	50                   	push   eax
  50c26e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50c275:	83 ec 34             	sub    esp,0x34
  50c278:	53                   	push   ebx
  50c279:	55                   	push   ebp
  50c27a:	8b e9                	mov    ebp,ecx
  50c27c:	56                   	push   esi
  50c27d:	8b 75 70             	mov    esi,DWORD PTR [ebp+0x70]
  50c280:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c283:	33 db                	xor    ebx,ebx
  50c285:	3b c3                	cmp    eax,ebx
  50c287:	89 74 24 18          	mov    DWORD PTR [esp+0x18],esi
  50c28b:	0f 84 02 02 00 00    	je     0x50c493
  50c291:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  50c294:	57                   	push   edi
  50c295:	e8 a6 66 f4 ff       	call   0x452940
  50c29a:	8b f8                	mov    edi,eax
  50c29c:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50c29f:	8d 48 50             	lea    ecx,[eax+0x50]
  50c2a2:	89 7c 24 20          	mov    DWORD PTR [esp+0x20],edi
  50c2a6:	e8 95 66 f4 ff       	call   0x452940
  50c2ab:	3b c7                	cmp    eax,edi
  50c2ad:	88 5c 24 13          	mov    BYTE PTR [esp+0x13],bl
  50c2b1:	75 05                	jne    0x50c2b8
  50c2b3:	c6 44 24 13 01       	mov    BYTE PTR [esp+0x13],0x1
  50c2b8:	3b fb                	cmp    edi,ebx
  50c2ba:	0f 84 bc 01 00 00    	je     0x50c47c
  50c2c0:	0f 8e 72 01 00 00    	jle    0x50c438
  50c2c6:	89 5c 24 18          	mov    DWORD PTR [esp+0x18],ebx
  50c2ca:	c7 44 24 14 58 00 00 	mov    DWORD PTR [esp+0x14],0x58
  50c2d1:	00 
  50c2d2:	8b 76 08             	mov    esi,DWORD PTR [esi+0x8]
  50c2d5:	8b ce                	mov    ecx,esi
  50c2d7:	e8 64 66 f4 ff       	call   0x452940
  50c2dc:	3b d8                	cmp    ebx,eax
  50c2de:	73 0a                	jae    0x50c2ea
  50c2e0:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  50c2e4:	8d 44 30 08          	lea    eax,[eax+esi*1+0x8]
  50c2e8:	eb 0a                	jmp    0x50c2f4
  50c2ea:	6a 0c                	push   0xc
  50c2ec:	e8 bf a6 11 00       	call   0x6269b0
  50c2f1:	83 c4 04             	add    esp,0x4
  50c2f4:	8b c8                	mov    ecx,eax
  50c2f6:	e8 d5 9d f4 ff       	call   0x4560d0
  50c2fb:	8b f0                	mov    esi,eax
  50c2fd:	85 f6                	test   esi,esi
  50c2ff:	0f 84 10 01 00 00    	je     0x50c415
  50c305:	6a 00                	push   0x0
  50c307:	6a 00                	push   0x0
  50c309:	56                   	push   esi
  50c30a:	8d 4c 24 3c          	lea    ecx,[esp+0x3c]
  50c30e:	e8 3d 14 ff ff       	call   0x4fd750
  50c313:	8b 0d 64 60 91 00    	mov    ecx,DWORD PTR ds:0x916064
  50c319:	51                   	push   ecx
  50c31a:	c7 44 24 50 00 00 00 	mov    DWORD PTR [esp+0x50],0x0
  50c321:	00 
  50c322:	e8 19 a0 f5 ff       	call   0x466340
  50c327:	83 c4 04             	add    esp,0x4
  50c32a:	89 44 24 24          	mov    DWORD PTR [esp+0x24],eax
  50c32e:	85 c0                	test   eax,eax
  50c330:	c6 44 24 4c 01       	mov    BYTE PTR [esp+0x4c],0x1
  50c335:	74 0d                	je     0x50c344
  50c337:	55                   	push   ebp
  50c338:	56                   	push   esi
  50c339:	8b c8                	mov    ecx,eax
  50c33b:	e8 20 fe ff ff       	call   0x50c160
  50c340:	8b f0                	mov    esi,eax
  50c342:	eb 02                	jmp    0x50c346
  50c344:	33 f6                	xor    esi,esi
  50c346:	85 f6                	test   esi,esi
  50c348:	c6 44 24 4c 00       	mov    BYTE PTR [esp+0x4c],0x0
  50c34d:	0f 84 08 01 00 00    	je     0x50c45b
  50c353:	8d 55 20             	lea    edx,[ebp+0x20]
  50c356:	8d 46 20             	lea    eax,[esi+0x20]
  50c359:	52                   	push   edx
  50c35a:	50                   	push   eax
  50c35b:	e8 80 8c f3 ff       	call   0x444fe0
  50c360:	8a 44 24 1b          	mov    al,BYTE PTR [esp+0x1b]
  50c364:	83 c4 08             	add    esp,0x8
  50c367:	84 c0                	test   al,al
  50c369:	74 77                	je     0x50c3e2
  50c36b:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  50c36f:	8b 78 08             	mov    edi,DWORD PTR [eax+0x8]
  50c372:	8d 4f 50             	lea    ecx,[edi+0x50]
  50c375:	e8 c6 65 f4 ff       	call   0x452940
  50c37a:	3b d8                	cmp    ebx,eax
  50c37c:	73 09                	jae    0x50c387
  50c37e:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  50c382:	8d 04 39             	lea    eax,[ecx+edi*1]
  50c385:	eb 0a                	jmp    0x50c391
  50c387:	6a 08                	push   0x8
  50c389:	e8 22 a6 11 00       	call   0x6269b0
  50c38e:	83 c4 04             	add    esp,0x4
  50c391:	8b 10                	mov    edx,DWORD PTR [eax]
  50c393:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  50c396:	89 44 24 2c          	mov    DWORD PTR [esp+0x2c],eax
  50c39a:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  50c39e:	89 54 24 28          	mov    DWORD PTR [esp+0x28],edx
  50c3a2:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  50c3a6:	da e9                	fucompp
  50c3a8:	df e0                	fnstsw ax
  50c3aa:	f6 c4 44             	test   ah,0x44
  50c3ad:	7b 0f                	jnp    0x50c3be
  50c3af:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  50c3b3:	d8 5c 24 2c          	fcomp  DWORD PTR [esp+0x2c]
  50c3b7:	df e0                	fnstsw ax
  50c3b9:	f6 c4 41             	test   ah,0x41
  50c3bc:	75 10                	jne    0x50c3ce
  50c3be:	c7 44 24 28 00 00 00 	mov    DWORD PTR [esp+0x28],0x0
  50c3c5:	00 
  50c3c6:	c7 44 24 2c 00 00 80 	mov    DWORD PTR [esp+0x2c],0x3f800000
  50c3cd:	3f 
  50c3ce:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  50c3d2:	8b 54 24 2c          	mov    edx,DWORD PTR [esp+0x2c]
  50c3d6:	8b 7c 24 20          	mov    edi,DWORD PTR [esp+0x20]
  50c3da:	89 4e 70             	mov    DWORD PTR [esi+0x70],ecx
  50c3dd:	89 56 74             	mov    DWORD PTR [esi+0x74],edx
  50c3e0:	eb 0e                	jmp    0x50c3f0
  50c3e2:	c7 46 70 00 00 00 00 	mov    DWORD PTR [esi+0x70],0x0
  50c3e9:	c7 46 74 f0 23 74 49 	mov    DWORD PTR [esi+0x74],0x497423f0
  50c3f0:	8b 4d 0c             	mov    ecx,DWORD PTR [ebp+0xc]
  50c3f3:	8d 45 08             	lea    eax,[ebp+0x8]
  50c3f6:	89 31                	mov    DWORD PTR [ecx],esi
  50c3f8:	89 70 04             	mov    DWORD PTR [eax+0x4],esi
  50c3fb:	89 4e 04             	mov    DWORD PTR [esi+0x4],ecx
  50c3fe:	89 06                	mov    DWORD PTR [esi],eax
  50c400:	66 ff 45 1c          	inc    WORD PTR [ebp+0x1c]
  50c404:	8d 4c 24 30          	lea    ecx,[esp+0x30]
  50c408:	c7 44 24 4c ff ff ff 	mov    DWORD PTR [esp+0x4c],0xffffffff
  50c40f:	ff 
  50c410:	e8 1b e0 f4 ff       	call   0x45a430
  50c415:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  50c419:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  50c41d:	8b 74 24 1c          	mov    esi,DWORD PTR [esp+0x1c]
  50c421:	43                   	inc    ebx
  50c422:	83 c2 08             	add    edx,0x8
  50c425:	83 c1 0c             	add    ecx,0xc
  50c428:	3b df                	cmp    ebx,edi
  50c42a:	89 54 24 14          	mov    DWORD PTR [esp+0x14],edx
  50c42e:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  50c432:	0f 8c 9a fe ff ff    	jl     0x50c2d2
  50c438:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  50c43b:	8b 88 84 00 00 00    	mov    ecx,DWORD PTR [eax+0x84]
  50c441:	5f                   	pop    edi
  50c442:	5e                   	pop    esi
  50c443:	89 4d 64             	mov    DWORD PTR [ebp+0x64],ecx
  50c446:	5d                   	pop    ebp
  50c447:	b0 01                	mov    al,0x1
  50c449:	5b                   	pop    ebx
  50c44a:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  50c44e:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c455:	83 c4 40             	add    esp,0x40
  50c458:	c2 04 00             	ret    0x4
  50c45b:	a0 a0 c1 91 00       	mov    al,ds:0x91c1a0
  50c460:	84 c0                	test   al,al
  50c462:	75 07                	jne    0x50c46b
  50c464:	c6 05 a0 c1 91 00 01 	mov    BYTE PTR ds:0x91c1a0,0x1
  50c46b:	8d 4c 24 30          	lea    ecx,[esp+0x30]
  50c46f:	c7 44 24 4c ff ff ff 	mov    DWORD PTR [esp+0x4c],0xffffffff
  50c476:	ff 
  50c477:	e8 b4 df f4 ff       	call   0x45a430
  50c47c:	5f                   	pop    edi
  50c47d:	5e                   	pop    esi
  50c47e:	5d                   	pop    ebp
  50c47f:	32 c0                	xor    al,al
  50c481:	5b                   	pop    ebx
  50c482:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  50c486:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c48d:	83 c4 40             	add    esp,0x40
  50c490:	c2 04 00             	ret    0x4
  50c493:	8b 4c 24 40          	mov    ecx,DWORD PTR [esp+0x40]
  50c497:	5e                   	pop    esi
  50c498:	5d                   	pop    ebp
  50c499:	32 c0                	xor    al,al
  50c49b:	5b                   	pop    ebx
  50c49c:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c4a3:	83 c4 40             	add    esp,0x40
  50c4a6:	c2 04 00             	ret    0x4
  50c4a9:	cc                   	int3
  50c4aa:	cc                   	int3
  50c4ab:	cc                   	int3
  50c4ac:	cc                   	int3
  50c4ad:	cc                   	int3
  50c4ae:	cc                   	int3
  50c4af:	cc                   	int3
  50c4b0:	56                   	push   esi
  50c4b1:	8b f1                	mov    esi,ecx
  50c4b3:	e8 38 83 ff ff       	call   0x5047f0
  50c4b8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50c4bb:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  50c4bf:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c4c2:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50c4c5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c4c8:	89 00                	mov    DWORD PTR [eax],eax
  50c4ca:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c4cd:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  50c4d0:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  50c4d7:	8b c6                	mov    eax,esi
  50c4d9:	5e                   	pop    esi
  50c4da:	c3                   	ret
  50c4db:	cc                   	int3
  50c4dc:	cc                   	int3
  50c4dd:	cc                   	int3
  50c4de:	cc                   	int3
  50c4df:	cc                   	int3
  50c4e0:	56                   	push   esi
  50c4e1:	8b f1                	mov    esi,ecx
  50c4e3:	e8 08 84 ff ff       	call   0x5048f0
  50c4e8:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  50c4eb:	c6 40 15 01          	mov    BYTE PTR [eax+0x15],0x1
  50c4ef:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c4f2:	89 40 04             	mov    DWORD PTR [eax+0x4],eax
  50c4f5:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c4f8:	89 00                	mov    DWORD PTR [eax],eax
  50c4fa:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  50c4fd:	89 40 08             	mov    DWORD PTR [eax+0x8],eax
  50c500:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  50c507:	8b c6                	mov    eax,esi
  50c509:	5e                   	pop    esi
  50c50a:	c3                   	ret
  50c50b:	cc                   	int3
  50c50c:	cc                   	int3
  50c50d:	cc                   	int3
  50c50e:	cc                   	int3
  50c50f:	cc                   	int3
  50c510:	6a ff                	push   0xffffffff
  50c512:	68 d0 e0 86 00       	push   0x86e0d0
  50c517:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  50c51d:	50                   	push   eax
  50c51e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  50c525:	83 ec 08             	sub    esp,0x8
  50c528:	53                   	push   ebx
  50c529:	56                   	push   esi
  50c52a:	8b f1                	mov    esi,ecx
  50c52c:	57                   	push   edi
  50c52d:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  50c531:	8b 8e 9c 03 00 00    	mov    ecx,DWORD PTR [esi+0x39c]
  50c537:	33 db                	xor    ebx,ebx
  50c539:	3b cb                	cmp    ecx,ebx
  50c53b:	c7 44 24 1c 04 00 00 	mov    DWORD PTR [esp+0x1c],0x4
  50c542:	00 
  50c543:	74 1b                	je     0x50c560
  50c545:	8b 86 a4 03 00 00    	mov    eax,DWORD PTR [esi+0x3a4]
  50c54b:	2b c1                	sub    eax,ecx
  50c54d:	c1 f8 03             	sar    eax,0x3
  50c550:	53                   	push   ebx
  50c551:	c1 e0 03             	shl    eax,0x3
  50c554:	50                   	push   eax
  50c555:	51                   	push   ecx
  50c556:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50c55b:	e8 10 3e 0c 00       	call   0x5d0370
  50c560:	8d be 80 03 00 00    	lea    edi,[esi+0x380]
  50c566:	89 9e 9c 03 00 00    	mov    DWORD PTR [esi+0x39c],ebx
  50c56c:	89 9e a0 03 00 00    	mov    DWORD PTR [esi+0x3a0],ebx
  50c572:	89 9e a4 03 00 00    	mov    DWORD PTR [esi+0x3a4],ebx
  50c578:	8b 07                	mov    eax,DWORD PTR [edi]
  50c57a:	3b c7                	cmp    eax,edi
  50c57c:	74 1b                	je     0x50c599
  50c57e:	8b ff                	mov    edi,edi
  50c580:	8b 08                	mov    ecx,DWORD PTR [eax]
  50c582:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  50c585:	89 0a                	mov    DWORD PTR [edx],ecx
  50c587:	50                   	push   eax
  50c588:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  50c58b:	e8 70 65 14 00       	call   0x652b00
  50c590:	8b 07                	mov    eax,DWORD PTR [edi]
  50c592:	83 c4 04             	add    esp,0x4
  50c595:	3b c7                	cmp    eax,edi
  50c597:	75 e7                	jne    0x50c580
  50c599:	8d 8e 78 03 00 00    	lea    ecx,[esi+0x378]
  50c59f:	c6 44 24 1c 02       	mov    BYTE PTR [esp+0x1c],0x2
  50c5a4:	e8 57 e0 ff ff       	call   0x50a600
  50c5a9:	8b 86 70 03 00 00    	mov    eax,DWORD PTR [esi+0x370]
  50c5af:	8b 08                	mov    ecx,DWORD PTR [eax]
  50c5b1:	8d be 6c 03 00 00    	lea    edi,[esi+0x36c]
  50c5b7:	50                   	push   eax
  50c5b8:	51                   	push   ecx
  50c5b9:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  50c5bd:	51                   	push   ecx
  50c5be:	8b cf                	mov    ecx,edi
  50c5c0:	c6 44 24 28 01       	mov    BYTE PTR [esp+0x28],0x1
  50c5c5:	e8 16 ee ff ff       	call   0x50b3e0
  50c5ca:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50c5cd:	3b c3                	cmp    eax,ebx
  50c5cf:	74 0e                	je     0x50c5df
  50c5d1:	53                   	push   ebx
  50c5d2:	6a 18                	push   0x18
  50c5d4:	50                   	push   eax
  50c5d5:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50c5da:	e8 91 3d 0c 00       	call   0x5d0370
  50c5df:	89 5f 04             	mov    DWORD PTR [edi+0x4],ebx
  50c5e2:	89 5f 08             	mov    DWORD PTR [edi+0x8],ebx
  50c5e5:	8b 86 64 03 00 00    	mov    eax,DWORD PTR [esi+0x364]
  50c5eb:	8b 08                	mov    ecx,DWORD PTR [eax]
  50c5ed:	8d be 60 03 00 00    	lea    edi,[esi+0x360]
  50c5f3:	50                   	push   eax
  50c5f4:	51                   	push   ecx
  50c5f5:	8d 54 24 18          	lea    edx,[esp+0x18]
  50c5f9:	52                   	push   edx
  50c5fa:	8b cf                	mov    ecx,edi
  50c5fc:	88 5c 24 28          	mov    BYTE PTR [esp+0x28],bl
  50c600:	e8 5b ec ff ff       	call   0x50b260
  50c605:	8b 47 04             	mov    eax,DWORD PTR [edi+0x4]
  50c608:	3b c3                	cmp    eax,ebx
  50c60a:	74 0e                	je     0x50c61a
  50c60c:	53                   	push   ebx
  50c60d:	6a 18                	push   0x18
  50c60f:	50                   	push   eax
  50c610:	b9 30 5b 92 00       	mov    ecx,0x925b30
  50c615:	e8 56 3d 0c 00       	call   0x5d0370
  50c61a:	68 60 7e 50 00       	push   0x507e60
  50c61f:	6a 42                	push   0x42
  50c621:	6a 08                	push   0x8
  50c623:	81 c6 0c 01 00 00    	add    esi,0x10c
  50c629:	56                   	push   esi
  50c62a:	89 5f 04             	mov    DWORD PTR [edi+0x4],ebx
  50c62d:	89 5f 08             	mov    DWORD PTR [edi+0x8],ebx
  50c630:	c7 44 24 2c ff ff ff 	mov    DWORD PTR [esp+0x2c],0xffffffff
  50c637:	ff 
  50c638:	e8 13 c9 2b 00       	call   0x7c8f50
  50c63d:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  50c641:	5f                   	pop    edi
  50c642:	5e                   	pop    esi
  50c643:	5b                   	pop    ebx
  50c644:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  50c64b:	83 c4 14             	add    esp,0x14
  50c64e:	c3                   	ret
  50c64f:	cc                   	int3
