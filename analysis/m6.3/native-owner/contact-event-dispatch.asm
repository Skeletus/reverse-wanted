
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

007816e0 <.text+0x3806e0>:
  7816e0:	c7 07 00 00 00 00    	mov    DWORD PTR [edi],0x0
  7816e6:	5f                   	pop    edi
  7816e7:	5e                   	pop    esi
  7816e8:	c3                   	ret
  7816e9:	cc                   	int3
  7816ea:	cc                   	int3
  7816eb:	cc                   	int3
  7816ec:	cc                   	int3
  7816ed:	cc                   	int3
  7816ee:	cc                   	int3
  7816ef:	cc                   	int3
  7816f0:	a1 a8 38 9b 00       	mov    eax,ds:0x9b38a8
  7816f5:	85 c0                	test   eax,eax
  7816f7:	0f 84 80 00 00 00    	je     0x78177d
  7816fd:	8b 48 1c             	mov    ecx,DWORD PTR [eax+0x1c]
  781700:	0f af 48 18          	imul   ecx,DWORD PTR [eax+0x18]
  781704:	53                   	push   ebx
  781705:	33 db                	xor    ebx,ebx
  781707:	85 c9                	test   ecx,ecx
  781709:	56                   	push   esi
  78170a:	7e 51                	jle    0x78175d
  78170c:	57                   	push   edi
  78170d:	8d 49 00             	lea    ecx,[ecx+0x0]
  781710:	8b 50 20             	mov    edx,DWORD PTR [eax+0x20]
  781713:	8b 3c 9a             	mov    edi,DWORD PTR [edx+ebx*4]
  781716:	85 ff                	test   edi,edi
  781718:	74 36                	je     0x781750
  78171a:	8b 37                	mov    esi,DWORD PTR [edi]
  78171c:	85 f6                	test   esi,esi
  78171e:	74 16                	je     0x781736
  781720:	8b ce                	mov    ecx,esi
  781722:	e8 49 bd ff ff       	call   0x77d470
  781727:	6a 00                	push   0x0
  781729:	6a 0c                	push   0xc
  78172b:	56                   	push   esi
  78172c:	b9 30 5b 92 00       	mov    ecx,0x925b30
  781731:	e8 3a ec e4 ff       	call   0x5d0370
  781736:	c7 07 00 00 00 00    	mov    DWORD PTR [edi],0x0
  78173c:	a1 a8 38 9b 00       	mov    eax,ds:0x9b38a8
  781741:	8b 48 20             	mov    ecx,DWORD PTR [eax+0x20]
  781744:	c7 04 99 00 00 00 00 	mov    DWORD PTR [ecx+ebx*4],0x0
  78174b:	a1 a8 38 9b 00       	mov    eax,ds:0x9b38a8
  781750:	8b 50 1c             	mov    edx,DWORD PTR [eax+0x1c]
  781753:	0f af 50 18          	imul   edx,DWORD PTR [eax+0x18]
  781757:	43                   	inc    ebx
  781758:	3b da                	cmp    ebx,edx
  78175a:	7c b4                	jl     0x781710
  78175c:	5f                   	pop    edi
  78175d:	8b f0                	mov    esi,eax
  78175f:	8b 40 20             	mov    eax,DWORD PTR [eax+0x20]
  781762:	50                   	push   eax
  781763:	e8 88 3e ce ff       	call   0x4655f0
  781768:	56                   	push   esi
  781769:	e8 92 13 ed ff       	call   0x652b00
  78176e:	83 c4 08             	add    esp,0x8
  781771:	5e                   	pop    esi
  781772:	c7 05 a8 38 9b 00 00 	mov    DWORD PTR ds:0x9b38a8,0x0
  781779:	00 00 00 
  78177c:	5b                   	pop    ebx
  78177d:	c7 05 ac 38 9b 00 00 	mov    DWORD PTR ds:0x9b38ac,0x0
  781784:	00 00 00 
  781787:	c3                   	ret
  781788:	cc                   	int3
  781789:	cc                   	int3
  78178a:	cc                   	int3
  78178b:	cc                   	int3
  78178c:	cc                   	int3
  78178d:	cc                   	int3
  78178e:	cc                   	int3
  78178f:	cc                   	int3
  781790:	e8 5b ff ff ff       	call   0x7816f0
  781795:	a1 ac 38 9b 00       	mov    eax,ds:0x9b38ac
  78179a:	50                   	push   eax
  78179b:	e8 10 b7 fe ff       	call   0x76ceb0
  7817a0:	59                   	pop    ecx
  7817a1:	c3                   	ret
  7817a2:	cc                   	int3
  7817a3:	cc                   	int3
  7817a4:	cc                   	int3
  7817a5:	cc                   	int3
  7817a6:	cc                   	int3
  7817a7:	cc                   	int3
  7817a8:	cc                   	int3
  7817a9:	cc                   	int3
  7817aa:	cc                   	int3
  7817ab:	cc                   	int3
  7817ac:	cc                   	int3
  7817ad:	cc                   	int3
  7817ae:	cc                   	int3
  7817af:	cc                   	int3
  7817b0:	83 ec 10             	sub    esp,0x10
  7817b3:	53                   	push   ebx
  7817b4:	56                   	push   esi
  7817b5:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  7817b9:	57                   	push   edi
  7817ba:	8b 7c 24 20          	mov    edi,DWORD PTR [esp+0x20]
  7817be:	f7 47 10 00 00 80 00 	test   DWORD PTR [edi+0x10],0x800000
  7817c5:	8b d9                	mov    ebx,ecx
  7817c7:	74 4c                	je     0x781815
  7817c9:	85 f6                	test   esi,esi
  7817cb:	74 40                	je     0x78180d
  7817cd:	a1 b4 fe 92 00       	mov    eax,ds:0x92feb4
  7817d2:	8b 0d bc fe 92 00    	mov    ecx,DWORD PTR ds:0x92febc
  7817d8:	56                   	push   esi
  7817d9:	8d 14 c8             	lea    edx,[eax+ecx*8]
  7817dc:	52                   	push   edx
  7817dd:	50                   	push   eax
  7817de:	e8 0d 3a e5 ff       	call   0x5d51f0
  7817e3:	83 c4 0c             	add    esp,0xc
  7817e6:	85 c0                	test   eax,eax
  7817e8:	74 23                	je     0x78180d
  7817ea:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  7817ed:	85 c9                	test   ecx,ecx
  7817ef:	74 1c                	je     0x78180d
  7817f1:	8d 44 24 0c          	lea    eax,[esp+0xc]
  7817f5:	50                   	push   eax
  7817f6:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  7817fa:	51                   	push   ecx
  7817fb:	8b 4b 08             	mov    ecx,DWORD PTR [ebx+0x8]
  7817fe:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  781802:	89 74 24 18          	mov    DWORD PTR [esp+0x18],esi
  781806:	e8 65 ea ff ff       	call   0x780270
  78180b:	eb 08                	jmp    0x781815
  78180d:	56                   	push   esi
  78180e:	8b cf                	mov    ecx,edi
  781810:	e8 8b 50 fe ff       	call   0x7668a0
  781815:	f7 47 10 00 00 00 04 	test   DWORD PTR [edi+0x10],0x4000000
  78181c:	74 08                	je     0x781826
  78181e:	56                   	push   esi
  78181f:	8b cf                	mov    ecx,edi
  781821:	e8 7a 50 fe ff       	call   0x7668a0
  781826:	f7 47 10 00 00 80 04 	test   DWORD PTR [edi+0x10],0x4800000
  78182d:	75 08                	jne    0x781837
  78182f:	56                   	push   esi
  781830:	8b cf                	mov    ecx,edi
  781832:	e8 69 50 fe ff       	call   0x7668a0
  781837:	5f                   	pop    edi
  781838:	5e                   	pop    esi
  781839:	5b                   	pop    ebx
  78183a:	83 c4 10             	add    esp,0x10
  78183d:	c2 08 00             	ret    0x8
