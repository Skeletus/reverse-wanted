
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0050c260 <.text+0x10b260>:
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
