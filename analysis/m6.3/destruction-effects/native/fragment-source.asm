
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00677540 <.text+0x276540>:
  677540:	6a ff                	push   0xffffffff
  677542:	68 c2 aa 87 00       	push   0x87aac2
  677547:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  67754d:	50                   	push   eax
  67754e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  677555:	51                   	push   ecx
  677556:	53                   	push   ebx
  677557:	55                   	push   ebp
  677558:	56                   	push   esi
  677559:	8b f1                	mov    esi,ecx
  67755b:	8b 86 94 00 00 00    	mov    eax,DWORD PTR [esi+0x94]
  677561:	85 c0                	test   eax,eax
  677563:	57                   	push   edi
  677564:	0f 84 ff 00 00 00    	je     0x677669
  67756a:	8a 46 14             	mov    al,BYTE PTR [esi+0x14]
  67756d:	84 c0                	test   al,al
  67756f:	0f 85 f4 00 00 00    	jne    0x677669
  677575:	81 3d 44 d9 92 00 f8 	cmp    DWORD PTR ds:0x92d944,0x8f8
  67757c:	08 00 00 
  67757f:	0f 87 e4 00 00 00    	ja     0x677669
  677585:	8d 44 24 24          	lea    eax,[esp+0x24]
  677589:	8d 4e cc             	lea    ecx,[esi-0x34]
  67758c:	50                   	push   eax
  67758d:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  677591:	e8 8a 3a ff ff       	call   0x66b020
  677596:	8b d8                	mov    ebx,eax
  677598:	85 db                	test   ebx,ebx
  67759a:	0f 8c c9 00 00 00    	jl     0x677669
  6775a0:	8b 16                	mov    edx,DWORD PTR [esi]
  6775a2:	8b ce                	mov    ecx,esi
  6775a4:	ff 52 40             	call   DWORD PTR [edx+0x40]
  6775a7:	8b 54 24 28          	mov    edx,DWORD PTR [esp+0x28]
  6775ab:	51                   	push   ecx
  6775ac:	8b cc                	mov    ecx,esp
  6775ae:	89 11                	mov    DWORD PTR [ecx],edx
  6775b0:	8b 48 2c             	mov    ecx,DWORD PTR [eax+0x2c]
  6775b3:	50                   	push   eax
  6775b4:	e8 e7 30 ff ff       	call   0x66a6a0
  6775b9:	8b e8                	mov    ebp,eax
  6775bb:	85 ed                	test   ebp,ebp
  6775bd:	0f 84 a6 00 00 00    	je     0x677669
  6775c3:	51                   	push   ecx
  6775c4:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  6775c8:	8b c4                	mov    eax,esp
  6775ca:	89 64 24 2c          	mov    DWORD PTR [esp+0x2c],esp
  6775ce:	89 08                	mov    DWORD PTR [eax],ecx
  6775d0:	e8 9b 40 ff ff       	call   0x66b670
  6775d5:	83 c4 04             	add    esp,0x4
  6775d8:	85 c0                	test   eax,eax
  6775da:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  6775de:	0f 84 85 00 00 00    	je     0x677669
  6775e4:	8b 86 94 00 00 00    	mov    eax,DWORD PTR [esi+0x94]
  6775ea:	8d 53 01             	lea    edx,[ebx+0x1]
  6775ed:	c1 e2 04             	shl    edx,0x4
  6775f0:	8b 3c 02             	mov    edi,DWORD PTR [edx+eax*1]
  6775f3:	85 ff                	test   edi,edi
  6775f5:	74 72                	je     0x677669
  6775f7:	6a 00                	push   0x0
  6775f9:	68 e4 00 00 00       	push   0xe4
  6775fe:	b9 30 5b 92 00       	mov    ecx,0x925b30
  677603:	e8 c8 b3 f5 ff       	call   0x5d29d0
  677608:	89 44 24 2c          	mov    DWORD PTR [esp+0x2c],eax
  67760c:	85 c0                	test   eax,eax
  67760e:	c7 44 24 1c 00 00 00 	mov    DWORD PTR [esp+0x1c],0x0
  677615:	00 
  677616:	74 51                	je     0x677669
  677618:	8b 8e 94 00 00 00    	mov    ecx,DWORD PTR [esi+0x94]
  67761e:	8b 54 24 28          	mov    edx,DWORD PTR [esp+0x28]
  677622:	6a 01                	push   0x1
  677624:	53                   	push   ebx
  677625:	51                   	push   ecx
  677626:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  67762a:	52                   	push   edx
  67762b:	51                   	push   ecx
  67762c:	51                   	push   ecx
  67762d:	8b 4c 24 3c          	mov    ecx,DWORD PTR [esp+0x3c]
  677631:	8b d4                	mov    edx,esp
  677633:	89 64 24 40          	mov    DWORD PTR [esp+0x40],esp
  677637:	55                   	push   ebp
  677638:	51                   	push   ecx
  677639:	89 0a                	mov    DWORD PTR [edx],ecx
  67763b:	8b 57 08             	mov    edx,DWORD PTR [edi+0x8]
  67763e:	8b f4                	mov    esi,esp
  677640:	8b c8                	mov    ecx,eax
  677642:	89 64 24 44          	mov    DWORD PTR [esp+0x44],esp
  677646:	89 16                	mov    DWORD PTR [esi],edx
  677648:	e8 73 ac ff ff       	call   0x6722c0
  67764d:	85 c0                	test   eax,eax
  67764f:	74 18                	je     0x677669
  677651:	83 c0 34             	add    eax,0x34
  677654:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  677658:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  67765f:	5f                   	pop    edi
  677660:	5e                   	pop    esi
  677661:	5d                   	pop    ebp
  677662:	5b                   	pop    ebx
  677663:	83 c4 10             	add    esp,0x10
  677666:	c2 0c 00             	ret    0xc
  677669:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  67766d:	5f                   	pop    edi
  67766e:	5e                   	pop    esi
  67766f:	5d                   	pop    ebp
  677670:	33 c0                	xor    eax,eax
  677672:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  677679:	5b                   	pop    ebx
  67767a:	83 c4 10             	add    esp,0x10
  67767d:	c2 0c 00             	ret    0xc
  677680:	56                   	push   esi
  677681:	57                   	push   edi
  677682:	8b f9                	mov    edi,ecx
  677684:	8b b7 d0 00 00 00    	mov    esi,DWORD PTR [edi+0xd0]
  67768a:	85 f6                	test   esi,esi
  67768c:	74 20                	je     0x6776ae
  67768e:	8b ce                	mov    ecx,esi
  677690:	e8 ab 84 ff ff       	call   0x66fb40
  677695:	6a 00                	push   0x0
  677697:	6a 08                	push   0x8
  677699:	56                   	push   esi
  67769a:	b9 30 5b 92 00       	mov    ecx,0x925b30
  67769f:	e8 cc 8c f5 ff       	call   0x5d0370
  6776a4:	c7 87 d0 00 00 00 00 	mov    DWORD PTR [edi+0xd0],0x0
  6776ab:	00 00 00 
  6776ae:	5f                   	pop    edi
  6776af:	5e                   	pop    esi
  6776b0:	c3                   	ret
  6776b1:	cc                   	int3
  6776b2:	cc                   	int3
  6776b3:	cc                   	int3
  6776b4:	cc                   	int3
  6776b5:	cc                   	int3
  6776b6:	cc                   	int3
  6776b7:	cc                   	int3
  6776b8:	cc                   	int3
  6776b9:	cc                   	int3
  6776ba:	cc                   	int3
  6776bb:	cc                   	int3
  6776bc:	cc                   	int3
  6776bd:	cc                   	int3
  6776be:	cc                   	int3
  6776bf:	cc                   	int3
