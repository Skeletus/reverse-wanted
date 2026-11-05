
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0063b650 <.text+0x23a650>:
  63b650:	c3                   	ret
  63b651:	cc                   	int3
  63b652:	cc                   	int3
  63b653:	cc                   	int3
  63b654:	cc                   	int3
  63b655:	cc                   	int3
  63b656:	cc                   	int3
  63b657:	cc                   	int3
  63b658:	cc                   	int3
  63b659:	cc                   	int3
  63b65a:	cc                   	int3
  63b65b:	cc                   	int3
  63b65c:	cc                   	int3
  63b65d:	cc                   	int3
  63b65e:	cc                   	int3
  63b65f:	cc                   	int3
  63b660:	6a ff                	push   0xffffffff
  63b662:	68 e8 94 87 00       	push   0x8794e8
  63b667:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  63b66d:	50                   	push   eax
  63b66e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  63b675:	51                   	push   ecx
  63b676:	56                   	push   esi
  63b677:	8b f1                	mov    esi,ecx
  63b679:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  63b67d:	c7 46 04 40 00 00 00 	mov    DWORD PTR [esi+0x4],0x40
  63b684:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  63b688:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  63b68c:	8d 46 08             	lea    eax,[esi+0x8]
  63b68f:	89 08                	mov    DWORD PTR [eax],ecx
  63b691:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  63b695:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  63b698:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  63b69c:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  63b69f:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  63b6a3:	8d 46 18             	lea    eax,[esi+0x18]
  63b6a6:	89 08                	mov    DWORD PTR [eax],ecx
  63b6a8:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  63b6ac:	89 56 14             	mov    DWORD PTR [esi+0x14],edx
  63b6af:	8b 54 24 2c          	mov    edx,DWORD PTR [esp+0x2c]
  63b6b3:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  63b6b6:	8b 54 24 34          	mov    edx,DWORD PTR [esp+0x34]
  63b6ba:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  63b6bd:	8b 4c 24 3c          	mov    ecx,DWORD PTR [esp+0x3c]
  63b6c1:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  63b6c4:	8a 44 24 38          	mov    al,BYTE PTR [esp+0x38]
  63b6c8:	88 46 28             	mov    BYTE PTR [esi+0x28],al
  63b6cb:	8b 44 24 40          	mov    eax,DWORD PTR [esp+0x40]
  63b6cf:	85 c0                	test   eax,eax
  63b6d1:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  63b6d8:	00 
  63b6d9:	c7 06 a8 7c 8a 00    	mov    DWORD PTR [esi],0x8a7ca8
  63b6df:	89 4e 2c             	mov    DWORD PTR [esi+0x2c],ecx
  63b6e2:	89 46 30             	mov    DWORD PTR [esi+0x30],eax
  63b6e5:	0f 84 82 00 00 00    	je     0x63b76d
  63b6eb:	8b 15 bc fe 92 00    	mov    edx,DWORD PTR ds:0x92febc
  63b6f1:	50                   	push   eax
  63b6f2:	a1 b4 fe 92 00       	mov    eax,ds:0x92feb4
  63b6f7:	8d 0c d0             	lea    ecx,[eax+edx*8]
  63b6fa:	51                   	push   ecx
  63b6fb:	50                   	push   eax
  63b6fc:	e8 ef 9a f9 ff       	call   0x5d51f0
  63b701:	83 c4 0c             	add    esp,0xc
  63b704:	85 c0                	test   eax,eax
  63b706:	74 65                	je     0x63b76d
  63b708:	57                   	push   edi
  63b709:	8b 78 04             	mov    edi,DWORD PTR [eax+0x4]
  63b70c:	85 ff                	test   edi,edi
  63b70e:	74 48                	je     0x63b758
  63b710:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  63b713:	85 c0                	test   eax,eax
  63b715:	74 3a                	je     0x63b751
  63b717:	8b 15 1c 05 93 00    	mov    edx,DWORD PTR ds:0x93051c
  63b71d:	50                   	push   eax
  63b71e:	a1 14 05 93 00       	mov    eax,ds:0x930514
  63b723:	8d 0c d0             	lea    ecx,[eax+edx*8]
  63b726:	51                   	push   ecx
  63b727:	50                   	push   eax
  63b728:	e8 c3 9a f9 ff       	call   0x5d51f0
  63b72d:	83 c4 0c             	add    esp,0xc
  63b730:	85 c0                	test   eax,eax
  63b732:	74 1d                	je     0x63b751
  63b734:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  63b737:	85 c0                	test   eax,eax
  63b739:	74 16                	je     0x63b751
  63b73b:	8b 10                	mov    edx,DWORD PTR [eax]
  63b73d:	55                   	push   ebp
  63b73e:	8b c8                	mov    ecx,eax
  63b740:	ff 52 0c             	call   DWORD PTR [edx+0xc]
  63b743:	8b e8                	mov    ebp,eax
  63b745:	8b 07                	mov    eax,DWORD PTR [edi]
  63b747:	8b cf                	mov    ecx,edi
  63b749:	ff 50 70             	call   DWORD PTR [eax+0x70]
  63b74c:	3b e8                	cmp    ebp,eax
  63b74e:	5d                   	pop    ebp
  63b74f:	75 07                	jne    0x63b758
  63b751:	c7 46 14 00 00 00 00 	mov    DWORD PTR [esi+0x14],0x0
  63b758:	5f                   	pop    edi
  63b759:	8b c6                	mov    eax,esi
  63b75b:	5e                   	pop    esi
  63b75c:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  63b760:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b767:	83 c4 10             	add    esp,0x10
  63b76a:	c2 2c 00             	ret    0x2c
  63b76d:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  63b771:	8b c6                	mov    eax,esi
  63b773:	5e                   	pop    esi
  63b774:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b77b:	83 c4 10             	add    esp,0x10
  63b77e:	c2 2c 00             	ret    0x2c
  63b781:	cc                   	int3
  63b782:	cc                   	int3
  63b783:	cc                   	int3
  63b784:	cc                   	int3
  63b785:	cc                   	int3
  63b786:	cc                   	int3
  63b787:	cc                   	int3
  63b788:	cc                   	int3
  63b789:	cc                   	int3
  63b78a:	cc                   	int3
  63b78b:	cc                   	int3
  63b78c:	cc                   	int3
  63b78d:	cc                   	int3
  63b78e:	cc                   	int3
  63b78f:	cc                   	int3
  63b790:	6a ff                	push   0xffffffff
  63b792:	68 0b 95 87 00       	push   0x87950b
  63b797:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  63b79d:	50                   	push   eax
  63b79e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  63b7a5:	81 ec c8 00 00 00    	sub    esp,0xc8
  63b7ab:	53                   	push   ebx
  63b7ac:	55                   	push   ebp
  63b7ad:	8b e9                	mov    ebp,ecx
  63b7af:	56                   	push   esi
  63b7b0:	57                   	push   edi
  63b7b1:	89 6c 24 38          	mov    DWORD PTR [esp+0x38],ebp
  63b7b5:	c7 45 00 a8 7c 8a 00 	mov    DWORD PTR [ebp+0x0],0x8a7ca8
  63b7bc:	8d 45 18             	lea    eax,[ebp+0x18]
  63b7bf:	8b 08                	mov    ecx,DWORD PTR [eax]
  63b7c1:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  63b7c4:	89 4c 24 28          	mov    DWORD PTR [esp+0x28],ecx
  63b7c8:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  63b7cb:	89 54 24 2c          	mov    DWORD PTR [esp+0x2c],edx
  63b7cf:	8b 50 0c             	mov    edx,DWORD PTR [eax+0xc]
  63b7d2:	8d 84 24 98 00 00 00 	lea    eax,[esp+0x98]
  63b7d9:	89 4c 24 30          	mov    DWORD PTR [esp+0x30],ecx
  63b7dd:	50                   	push   eax
  63b7de:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  63b7e2:	51                   	push   ecx
  63b7e3:	c7 84 24 e8 00 00 00 	mov    DWORD PTR [esp+0xe8],0x0
  63b7ea:	00 00 00 00 
  63b7ee:	89 54 24 3c          	mov    DWORD PTR [esp+0x3c],edx
  63b7f2:	e8 19 f1 f8 ff       	call   0x5ca910
  63b7f7:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  63b7fa:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  63b7fd:	8b 4d 10             	mov    ecx,DWORD PTR [ebp+0x10]
  63b800:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  63b804:	89 84 24 d4 00 00 00 	mov    DWORD PTR [esp+0xd4],eax
  63b80b:	8b 45 14             	mov    eax,DWORD PTR [ebp+0x14]
  63b80e:	89 54 24 1c          	mov    DWORD PTR [esp+0x1c],edx
  63b812:	c7 44 24 28 00 00 80 	mov    DWORD PTR [esp+0x28],0x3f800000
  63b819:	3f 
  63b81a:	89 94 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],edx
  63b821:	8b 54 24 28          	mov    edx,DWORD PTR [esp+0x28]
  63b825:	83 c4 08             	add    esp,0x8
  63b828:	85 c0                	test   eax,eax
  63b82a:	89 4c 24 1c          	mov    DWORD PTR [esp+0x1c],ecx
  63b82e:	89 8c 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],ecx
  63b835:	89 94 24 d4 00 00 00 	mov    DWORD PTR [esp+0xd4],edx
  63b83c:	0f 84 d9 00 00 00    	je     0x63b91b
  63b842:	8b 0d 1c 05 93 00    	mov    ecx,DWORD PTR ds:0x93051c
  63b848:	50                   	push   eax
  63b849:	a1 14 05 93 00       	mov    eax,ds:0x930514
  63b84e:	8d 14 c8             	lea    edx,[eax+ecx*8]
  63b851:	52                   	push   edx
  63b852:	50                   	push   eax
  63b853:	e8 98 99 f9 ff       	call   0x5d51f0
  63b858:	83 c4 0c             	add    esp,0xc
  63b85b:	85 c0                	test   eax,eax
  63b85d:	0f 84 b8 00 00 00    	je     0x63b91b
  63b863:	8b 58 04             	mov    ebx,DWORD PTR [eax+0x4]
  63b866:	85 db                	test   ebx,ebx
  63b868:	0f 84 ad 00 00 00    	je     0x63b91b
  63b86e:	8b 03                	mov    eax,DWORD PTR [ebx]
  63b870:	8b cb                	mov    ecx,ebx
  63b872:	ff 50 20             	call   DWORD PTR [eax+0x20]
  63b875:	85 c0                	test   eax,eax
  63b877:	74 08                	je     0x63b881
  63b879:	8b 45 2c             	mov    eax,DWORD PTR [ebp+0x2c]
  63b87c:	e9 93 00 00 00       	jmp    0x63b914
  63b881:	8a 4d 28             	mov    cl,BYTE PTR [ebp+0x28]
  63b884:	8d 54 24 3c          	lea    edx,[esp+0x3c]
  63b888:	52                   	push   edx
  63b889:	88 4c 24 14          	mov    BYTE PTR [esp+0x14],cl
  63b88d:	e8 5e 57 fe ff       	call   0x620ff0
  63b892:	c7 44 24 44 ac 7f b4 	mov    DWORD PTR [esp+0x44],0xa6b47fac
  63b899:	a6 
  63b89a:	8d 44 24 40          	lea    eax,[esp+0x40]
  63b89e:	89 44 24 48          	mov    DWORD PTR [esp+0x48],eax
  63b8a2:	83 ec 0c             	sub    esp,0xc
  63b8a5:	8b c4                	mov    eax,esp
  63b8a7:	b9 10 00 00 00       	mov    ecx,0x10
  63b8ac:	8d b4 24 a8 00 00 00 	lea    esi,[esp+0xa8]
  63b8b3:	8d 7c 24 5c          	lea    edi,[esp+0x5c]
  63b8b7:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  63b8b9:	8b 54 24 4c          	mov    edx,DWORD PTR [esp+0x4c]
  63b8bd:	8a 4c 24 20          	mov    cl,BYTE PTR [esp+0x20]
  63b8c1:	88 8c 24 9c 00 00 00 	mov    BYTE PTR [esp+0x9c],cl
  63b8c8:	89 9c 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],ebx
  63b8cf:	c6 84 24 a4 00 00 00 	mov    BYTE PTR [esp+0xa4],0x0
  63b8d6:	00 
  63b8d7:	89 10                	mov    DWORD PTR [eax],edx
  63b8d9:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  63b8dd:	89 64 24 34          	mov    DWORD PTR [esp+0x34],esp
  63b8e1:	51                   	push   ecx
  63b8e2:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  63b8e5:	8b 54 24 58          	mov    edx,DWORD PTR [esp+0x58]
  63b8e9:	89 64 24 38          	mov    DWORD PTR [esp+0x38],esp
  63b8ed:	8b f4                	mov    esi,esp
  63b8ef:	68 9c 7c 8a 00       	push   0x8a7c9c
  63b8f4:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  63b8f7:	e8 44 09 f9 ff       	call   0x5cc240
  63b8fc:	83 c4 04             	add    esp,0x4
  63b8ff:	89 06                	mov    DWORD PTR [esi],eax
  63b901:	e8 0a 12 de ff       	call   0x41cb10
  63b906:	83 c4 14             	add    esp,0x14
  63b909:	85 c0                	test   eax,eax
  63b90b:	75 0e                	jne    0x63b91b
  63b90d:	8b 45 2c             	mov    eax,DWORD PTR [ebp+0x2c]
  63b910:	85 c0                	test   eax,eax
  63b912:	74 07                	je     0x63b91b
  63b914:	81 48 10 00 01 00 00 	or     DWORD PTR [eax+0x10],0x100
  63b91b:	8b 8c 24 d8 00 00 00 	mov    ecx,DWORD PTR [esp+0xd8]
  63b922:	5f                   	pop    edi
  63b923:	5e                   	pop    esi
  63b924:	c7 45 00 f8 66 8a 00 	mov    DWORD PTR [ebp+0x0],0x8a66f8
  63b92b:	5d                   	pop    ebp
  63b92c:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b933:	5b                   	pop    ebx
  63b934:	81 c4 d4 00 00 00    	add    esp,0xd4
  63b93a:	c3                   	ret
  63b93b:	cc                   	int3
  63b93c:	cc                   	int3
  63b93d:	cc                   	int3
  63b93e:	cc                   	int3
  63b93f:	cc                   	int3
