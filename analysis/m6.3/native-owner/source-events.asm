
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0066b380 <.text+0x26a380>:
  66b380:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  66b384:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  66b387:	8a 50 04             	mov    dl,BYTE PTR [eax+0x4]
  66b38a:	d9 59 64             	fstp   DWORD PTR [ecx+0x64]
  66b38d:	88 51 68             	mov    BYTE PTR [ecx+0x68],dl
  66b390:	8b 89 dc 00 00 00    	mov    ecx,DWORD PTR [ecx+0xdc]
  66b396:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  66b399:	b0 01                	mov    al,0x1
  66b39b:	c2 04 00             	ret    0x4
  66b39e:	cc                   	int3
  66b39f:	cc                   	int3
  66b3a0:	8b 81 b0 00 00 00    	mov    eax,DWORD PTR [ecx+0xb0]
  66b3a6:	81 c1 b0 00 00 00    	add    ecx,0xb0
  66b3ac:	ff 60 04             	jmp    DWORD PTR [eax+0x4]
  66b3af:	cc                   	int3
  66b3b0:	56                   	push   esi
  66b3b1:	57                   	push   edi
  66b3b2:	8b f9                	mov    edi,ecx
  66b3b4:	8b 87 50 ff ff ff    	mov    eax,DWORD PTR [edi-0xb0]
  66b3ba:	8d b7 50 ff ff ff    	lea    esi,[edi-0xb0]
  66b3c0:	8b ce                	mov    ecx,esi
  66b3c2:	ff 50 64             	call   DWORD PTR [eax+0x64]
  66b3c5:	8b 16                	mov    edx,DWORD PTR [esi]
  66b3c7:	8b ce                	mov    ecx,esi
  66b3c9:	ff 52 7c             	call   DWORD PTR [edx+0x7c]
  66b3cc:	8d b7 1c ff ff ff    	lea    esi,[edi-0xe4]
  66b3d2:	8b ce                	mov    ecx,esi
  66b3d4:	e8 47 38 08 00       	call   0x6eec20
  66b3d9:	8b ce                	mov    ecx,esi
  66b3db:	e8 a0 eb 07 00       	call   0x6e9f80
  66b3e0:	8b ce                	mov    ecx,esi
  66b3e2:	e8 79 eb 07 00       	call   0x6e9f60
  66b3e7:	8b b6 d0 00 00 00    	mov    esi,DWORD PTR [esi+0xd0]
  66b3ed:	85 f6                	test   esi,esi
  66b3ef:	74 09                	je     0x66b3fa
  66b3f1:	8b 36                	mov    esi,DWORD PTR [esi]
  66b3f3:	81 66 10 ff fe ff ff 	and    DWORD PTR [esi+0x10],0xfffffeff
  66b3fa:	5f                   	pop    edi
  66b3fb:	5e                   	pop    esi
  66b3fc:	c3                   	ret
  66b3fd:	cc                   	int3
  66b3fe:	cc                   	int3
  66b3ff:	cc                   	int3
  66b400:	56                   	push   esi
  66b401:	8b f1                	mov    esi,ecx
  66b403:	8b 46 18             	mov    eax,DWORD PTR [esi+0x18]
  66b406:	85 c0                	test   eax,eax
  66b408:	74 05                	je     0x66b40f
  66b40a:	83 c0 34             	add    eax,0x34
  66b40d:	eb 02                	jmp    0x66b411
  66b40f:	33 c0                	xor    eax,eax
  66b411:	50                   	push   eax
  66b412:	8b ce                	mov    ecx,esi
  66b414:	e8 e7 f2 dc ff       	call   0x43a700
  66b419:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  66b41d:	85 c0                	test   eax,eax
  66b41f:	c7 06 f8 94 8a 00    	mov    DWORD PTR [esi],0x8a94f8
  66b425:	89 46 18             	mov    DWORD PTR [esi+0x18],eax
  66b428:	74 0e                	je     0x66b438
  66b42a:	05 94 00 00 00       	add    eax,0x94
  66b42f:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  66b432:	8b c6                	mov    eax,esi
  66b434:	5e                   	pop    esi
  66b435:	c2 04 00             	ret    0x4
  66b438:	33 c0                	xor    eax,eax
  66b43a:	89 46 14             	mov    DWORD PTR [esi+0x14],eax
  66b43d:	8b c6                	mov    eax,esi
  66b43f:	5e                   	pop    esi
  66b440:	c2 04 00             	ret    0x4
  66b443:	cc                   	int3
  66b444:	cc                   	int3
  66b445:	cc                   	int3
  66b446:	cc                   	int3
  66b447:	cc                   	int3
  66b448:	cc                   	int3
  66b449:	cc                   	int3
  66b44a:	cc                   	int3
  66b44b:	cc                   	int3
  66b44c:	cc                   	int3
  66b44d:	cc                   	int3
  66b44e:	cc                   	int3
  66b44f:	cc                   	int3
  66b450:	8b 49 18             	mov    ecx,DWORD PTR [ecx+0x18]
  66b453:	8b 01                	mov    eax,DWORD PTR [ecx]
  66b455:	ff 60 1c             	jmp    DWORD PTR [eax+0x1c]
  66b458:	cc                   	int3
  66b459:	cc                   	int3
  66b45a:	cc                   	int3
  66b45b:	cc                   	int3
  66b45c:	cc                   	int3
  66b45d:	cc                   	int3
  66b45e:	cc                   	int3
  66b45f:	cc                   	int3
  66b460:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  66b464:	6a 00                	push   0x0
  66b466:	50                   	push   eax
  66b467:	b9 30 5b 92 00       	mov    ecx,0x925b30
  66b46c:	e8 5f 75 f6 ff       	call   0x5d29d0
  66b471:	c3                   	ret
  66b472:	cc                   	int3
  66b473:	cc                   	int3
  66b474:	cc                   	int3
  66b475:	cc                   	int3
  66b476:	cc                   	int3
  66b477:	cc                   	int3
  66b478:	cc                   	int3
  66b479:	cc                   	int3
  66b47a:	cc                   	int3
  66b47b:	cc                   	int3
  66b47c:	cc                   	int3
  66b47d:	cc                   	int3
  66b47e:	cc                   	int3
  66b47f:	cc                   	int3
  66b480:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  66b484:	85 c0                	test   eax,eax
  66b486:	74 12                	je     0x66b49a
  66b488:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  66b48c:	6a 00                	push   0x0
  66b48e:	51                   	push   ecx
  66b48f:	50                   	push   eax
  66b490:	b9 30 5b 92 00       	mov    ecx,0x925b30
  66b495:	e8 d6 4e f6 ff       	call   0x5d0370
  66b49a:	c3                   	ret
  66b49b:	cc                   	int3
  66b49c:	cc                   	int3
  66b49d:	cc                   	int3
  66b49e:	cc                   	int3
  66b49f:	cc                   	int3
  66b4a0:	56                   	push   esi
  66b4a1:	8b f1                	mov    esi,ecx
  66b4a3:	8a 86 b8 00 00 00    	mov    al,BYTE PTR [esi+0xb8]
  66b4a9:	84 c0                	test   al,al
  66b4ab:	57                   	push   edi
  66b4ac:	74 29                	je     0x66b4d7
  66b4ae:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  66b4b2:	8b 86 b0 00 00 00    	mov    eax,DWORD PTR [esi+0xb0]
  66b4b8:	8d 8e b0 00 00 00    	lea    ecx,[esi+0xb0]
  66b4be:	57                   	push   edi
  66b4bf:	ff 50 04             	call   DWORD PTR [eax+0x4]
  66b4c2:	84 c0                	test   al,al
  66b4c4:	75 4d                	jne    0x66b513
  66b4c6:	be 28 30 8a 00       	mov    esi,0x8a3028
  66b4cb:	b9 10 00 00 00       	mov    ecx,0x10
  66b4d0:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  66b4d2:	5f                   	pop    edi
  66b4d3:	5e                   	pop    esi
  66b4d4:	c2 04 00             	ret    0x4
  66b4d7:	8b 16                	mov    edx,DWORD PTR [esi]
  66b4d9:	8b ce                	mov    ecx,esi
  66b4db:	ff 52 20             	call   DWORD PTR [edx+0x20]
  66b4de:	85 c0                	test   eax,eax
  66b4e0:	74 10                	je     0x66b4f2
  66b4e2:	8b 06                	mov    eax,DWORD PTR [esi]
  66b4e4:	8b ce                	mov    ecx,esi
  66b4e6:	ff 50 20             	call   DWORD PTR [eax+0x20]
  66b4e9:	8b 10                	mov    edx,DWORD PTR [eax]
  66b4eb:	5f                   	pop    edi
  66b4ec:	5e                   	pop    esi
  66b4ed:	8b c8                	mov    ecx,eax
  66b4ef:	ff 62 64             	jmp    DWORD PTR [edx+0x64]
  66b4f2:	8b 8e 9c 00 00 00    	mov    ecx,DWORD PTR [esi+0x9c]
  66b4f8:	85 c9                	test   ecx,ecx
  66b4fa:	74 07                	je     0x66b503
  66b4fc:	5f                   	pop    edi
  66b4fd:	5e                   	pop    esi
  66b4fe:	e9 ed ca ff ff       	jmp    0x667ff0
  66b503:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  66b507:	be 28 30 8a 00       	mov    esi,0x8a3028
  66b50c:	b9 10 00 00 00       	mov    ecx,0x10
  66b511:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  66b513:	5f                   	pop    edi
  66b514:	5e                   	pop    esi
  66b515:	c2 04 00             	ret    0x4
  66b518:	cc                   	int3
  66b519:	cc                   	int3
  66b51a:	cc                   	int3
  66b51b:	cc                   	int3
  66b51c:	cc                   	int3
  66b51d:	cc                   	int3
  66b51e:	cc                   	int3
  66b51f:	cc                   	int3
  66b520:	83 ec 10             	sub    esp,0x10
  66b523:	57                   	push   edi
  66b524:	8b f9                	mov    edi,ecx
  66b526:	8b 87 50 ff ff ff    	mov    eax,DWORD PTR [edi-0xb0]
  66b52c:	8d 8f 50 ff ff ff    	lea    ecx,[edi-0xb0]
  66b532:	ff 50 40             	call   DWORD PTR [eax+0x40]
  66b535:	85 c0                	test   eax,eax
  66b537:	0f 84 8e 00 00 00    	je     0x66b5cb
  66b53d:	0f bf 48 18          	movsx  ecx,WORD PTR [eax+0x18]
  66b541:	0f bf 50 1a          	movsx  edx,WORD PTR [eax+0x1a]
  66b545:	0f bf 40 1c          	movsx  eax,WORD PTR [eax+0x1c]
  66b549:	89 4c 24 04          	mov    DWORD PTR [esp+0x4],ecx
  66b54d:	8b 4f 0c             	mov    ecx,DWORD PTR [edi+0xc]
  66b550:	53                   	push   ebx
  66b551:	db 44 24 08          	fild   DWORD PTR [esp+0x8]
  66b555:	8b 5c 24 1c          	mov    ebx,DWORD PTR [esp+0x1c]
  66b559:	89 54 24 08          	mov    DWORD PTR [esp+0x8],edx
  66b55d:	56                   	push   esi
  66b55e:	d8 0d 60 0d 89 00    	fmul   DWORD PTR ds:0x890d60
  66b564:	53                   	push   ebx
  66b565:	51                   	push   ecx
  66b566:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  66b56a:	db 44 24 14          	fild   DWORD PTR [esp+0x14]
  66b56e:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  66b572:	d8 0d 60 0d 89 00    	fmul   DWORD PTR ds:0x890d60
  66b578:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  66b57c:	db 44 24 14          	fild   DWORD PTR [esp+0x14]
  66b580:	d8 0d 60 0d 89 00    	fmul   DWORD PTR ds:0x890d60
  66b586:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  66b58a:	e8 81 f3 f5 ff       	call   0x5ca910
  66b58f:	8d 73 30             	lea    esi,[ebx+0x30]
  66b592:	56                   	push   esi
  66b593:	8d 54 24 1c          	lea    edx,[esp+0x1c]
  66b597:	53                   	push   ebx
  66b598:	52                   	push   edx
  66b599:	e8 d2 60 d9 ff       	call   0x401670
  66b59e:	d9 06                	fld    DWORD PTR [esi]
  66b5a0:	8b 47 0c             	mov    eax,DWORD PTR [edi+0xc]
  66b5a3:	d8 40 10             	fadd   DWORD PTR [eax+0x10]
  66b5a6:	83 c4 14             	add    esp,0x14
  66b5a9:	83 c0 10             	add    eax,0x10
  66b5ac:	d9 1e                	fstp   DWORD PTR [esi]
  66b5ae:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  66b5b1:	d8 46 04             	fadd   DWORD PTR [esi+0x4]
  66b5b4:	d9 5e 04             	fstp   DWORD PTR [esi+0x4]
  66b5b7:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  66b5ba:	b0 01                	mov    al,0x1
  66b5bc:	d8 46 08             	fadd   DWORD PTR [esi+0x8]
  66b5bf:	d9 5e 08             	fstp   DWORD PTR [esi+0x8]
  66b5c2:	5e                   	pop    esi
  66b5c3:	5b                   	pop    ebx
  66b5c4:	5f                   	pop    edi
  66b5c5:	83 c4 10             	add    esp,0x10
  66b5c8:	c2 04 00             	ret    0x4
  66b5cb:	32 c0                	xor    al,al
  66b5cd:	5f                   	pop    edi
  66b5ce:	83 c4 10             	add    esp,0x10
  66b5d1:	c2 04 00             	ret    0x4
  66b5d4:	cc                   	int3
  66b5d5:	cc                   	int3
  66b5d6:	cc                   	int3
  66b5d7:	cc                   	int3
  66b5d8:	cc                   	int3
  66b5d9:	cc                   	int3
  66b5da:	cc                   	int3
  66b5db:	cc                   	int3
  66b5dc:	cc                   	int3
  66b5dd:	cc                   	int3
  66b5de:	cc                   	int3
  66b5df:	cc                   	int3
  66b5e0:	8b 81 e0 00 00 00    	mov    eax,DWORD PTR [ecx+0xe0]
  66b5e6:	85 c0                	test   eax,eax
  66b5e8:	74 09                	je     0x66b5f3
  66b5ea:	81 c1 94 00 00 00    	add    ecx,0x94
  66b5f0:	89 48 14             	mov    DWORD PTR [eax+0x14],ecx
  66b5f3:	c3                   	ret
  66b5f4:	cc                   	int3
  66b5f5:	cc                   	int3
  66b5f6:	cc                   	int3
  66b5f7:	cc                   	int3
  66b5f8:	cc                   	int3
  66b5f9:	cc                   	int3
  66b5fa:	cc                   	int3
  66b5fb:	cc                   	int3
  66b5fc:	cc                   	int3
  66b5fd:	cc                   	int3
  66b5fe:	cc                   	int3
  66b5ff:	cc                   	int3
  66b600:	56                   	push   esi
  66b601:	8b 71 ec             	mov    esi,DWORD PTR [ecx-0x14]
  66b604:	85 f6                	test   esi,esi
  66b606:	74 23                	je     0x66b62b
  66b608:	8b 41 9c             	mov    eax,DWORD PTR [ecx-0x64]
  66b60b:	85 c0                	test   eax,eax
  66b60d:	75 1c                	jne    0x66b62b
  66b60f:	8b 81 78 ff ff ff    	mov    eax,DWORD PTR [ecx-0x88]
  66b615:	85 c0                	test   eax,eax
  66b617:	75 12                	jne    0x66b62b
  66b619:	8b 0e                	mov    ecx,DWORD PTR [esi]
  66b61b:	6a 00                	push   0x0
  66b61d:	e8 7e b2 0f 00       	call   0x7668a0
  66b622:	8b 36                	mov    esi,DWORD PTR [esi]
  66b624:	81 66 10 ff fe ff ff 	and    DWORD PTR [esi+0x10],0xfffffeff
  66b62b:	5e                   	pop    esi
  66b62c:	c3                   	ret
  66b62d:	cc                   	int3
  66b62e:	cc                   	int3
  66b62f:	cc                   	int3
