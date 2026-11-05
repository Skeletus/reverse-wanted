
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0066b730 <.text+0x26a730>:
  66b730:	8b 41 2c             	mov    eax,DWORD PTR [ecx+0x2c]
  66b733:	56                   	push   esi
  66b734:	50                   	push   eax
  66b735:	e8 56 85 0b 00       	call   0x723c90
  66b73a:	8b f0                	mov    esi,eax
  66b73c:	83 c4 04             	add    esp,0x4
  66b73f:	85 f6                	test   esi,esi
  66b741:	74 42                	je     0x66b785
  66b743:	0f bf 0e             	movsx  ecx,WORD PTR [esi]
  66b746:	51                   	push   ecx
  66b747:	e8 34 86 0b 00       	call   0x723d80
  66b74c:	83 c4 04             	add    esp,0x4
  66b74f:	85 c0                	test   eax,eax
  66b751:	74 32                	je     0x66b785
  66b753:	0f bf 4e 02          	movsx  ecx,WORD PTR [esi+0x2]
  66b757:	8b 50 20             	mov    edx,DWORD PTR [eax+0x20]
  66b75a:	c1 e1 06             	shl    ecx,0x6
  66b75d:	03 ca                	add    ecx,edx
  66b75f:	74 24                	je     0x66b785
  66b761:	0f bf 49 3e          	movsx  ecx,WORD PTR [ecx+0x3e]
  66b765:	8b 40 18             	mov    eax,DWORD PTR [eax+0x18]
  66b768:	8d 14 c9             	lea    edx,[ecx+ecx*8]
  66b76b:	8d 14 d0             	lea    edx,[eax+edx*8]
  66b76e:	85 d2                	test   edx,edx
  66b770:	74 13                	je     0x66b785
  66b772:	33 c0                	xor    eax,eax
  66b774:	8d 4a 18             	lea    ecx,[edx+0x18]
  66b777:	83 39 00             	cmp    DWORD PTR [ecx],0x0
  66b77a:	75 17                	jne    0x66b793
  66b77c:	40                   	inc    eax
  66b77d:	83 c1 04             	add    ecx,0x4
  66b780:	83 f8 04             	cmp    eax,0x4
  66b783:	7c f2                	jl     0x66b777
  66b785:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  66b789:	c7 00 a8 95 73 0c    	mov    DWORD PTR [eax],0xc7395a8
  66b78f:	5e                   	pop    esi
  66b790:	c2 04 00             	ret    0x4
  66b793:	8b 4c 82 18          	mov    ecx,DWORD PTR [edx+eax*4+0x18]
  66b797:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  66b79b:	89 08                	mov    DWORD PTR [eax],ecx
  66b79d:	5e                   	pop    esi
  66b79e:	c2 04 00             	ret    0x4
  66b7a1:	cc                   	int3
  66b7a2:	cc                   	int3
  66b7a3:	cc                   	int3
  66b7a4:	cc                   	int3
  66b7a5:	cc                   	int3
  66b7a6:	cc                   	int3
  66b7a7:	cc                   	int3
  66b7a8:	cc                   	int3
  66b7a9:	cc                   	int3
  66b7aa:	cc                   	int3
  66b7ab:	cc                   	int3
  66b7ac:	cc                   	int3
  66b7ad:	cc                   	int3
  66b7ae:	cc                   	int3
  66b7af:	cc                   	int3
  66b7b0:	8b 41 2c             	mov    eax,DWORD PTR [ecx+0x2c]
  66b7b3:	50                   	push   eax
  66b7b4:	e8 d7 84 0b 00       	call   0x723c90
  66b7b9:	83 c4 04             	add    esp,0x4
  66b7bc:	85 c0                	test   eax,eax
  66b7be:	74 0b                	je     0x66b7cb
  66b7c0:	80 60 04 ef          	and    BYTE PTR [eax+0x4],0xef
  66b7c4:	8b c8                	mov    ecx,eax
  66b7c6:	e9 55 d1 0b 00       	jmp    0x728920
  66b7cb:	c3                   	ret
  66b7cc:	cc                   	int3
  66b7cd:	cc                   	int3
  66b7ce:	cc                   	int3
  66b7cf:	cc                   	int3
  66b7d0:	8b 41 2c             	mov    eax,DWORD PTR [ecx+0x2c]
  66b7d3:	50                   	push   eax
  66b7d4:	e8 b7 84 0b 00       	call   0x723c90
  66b7d9:	83 c4 04             	add    esp,0x4
  66b7dc:	85 c0                	test   eax,eax
  66b7de:	74 0d                	je     0x66b7ed
  66b7e0:	0f b6 40 04          	movzx  eax,BYTE PTR [eax+0x4]
  66b7e4:	c1 e8 04             	shr    eax,0x4
  66b7e7:	f7 d0                	not    eax
  66b7e9:	83 e0 01             	and    eax,0x1
  66b7ec:	c3                   	ret
  66b7ed:	32 c0                	xor    al,al
  66b7ef:	c3                   	ret
  66b7f0:	8b 41 2c             	mov    eax,DWORD PTR [ecx+0x2c]
  66b7f3:	50                   	push   eax
  66b7f4:	e8 97 84 0b 00       	call   0x723c90
  66b7f9:	83 c4 04             	add    esp,0x4
  66b7fc:	85 c0                	test   eax,eax
  66b7fe:	74 0b                	je     0x66b80b
  66b800:	80 48 04 10          	or     BYTE PTR [eax+0x4],0x10
  66b804:	8b c8                	mov    ecx,eax
  66b806:	e9 15 d1 0b 00       	jmp    0x728920
  66b80b:	c3                   	ret
  66b80c:	cc                   	int3
  66b80d:	cc                   	int3
  66b80e:	cc                   	int3
  66b80f:	cc                   	int3
  66b810:	8b 41 38             	mov    eax,DWORD PTR [ecx+0x38]
  66b813:	85 c0                	test   eax,eax
  66b815:	74 06                	je     0x66b81d
  66b817:	89 88 f0 00 00 00    	mov    DWORD PTR [eax+0xf0],ecx
  66b81d:	c3                   	ret
  66b81e:	cc                   	int3
  66b81f:	cc                   	int3
  66b820:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  66b824:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  66b828:	56                   	push   esi
  66b829:	8b f1                	mov    esi,ecx
  66b82b:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  66b82f:	50                   	push   eax
  66b830:	51                   	push   ecx
  66b831:	52                   	push   edx
  66b832:	8b ce                	mov    ecx,esi
  66b834:	e8 77 b4 de ff       	call   0x456cb0
  66b839:	8b c6                	mov    eax,esi
  66b83b:	5e                   	pop    esi
  66b83c:	c2 0c 00             	ret    0xc
  66b83f:	cc                   	int3
  66b840:	e9 eb eb de ff       	jmp    0x45a430
  66b845:	cc                   	int3
  66b846:	cc                   	int3
  66b847:	cc                   	int3
  66b848:	cc                   	int3
  66b849:	cc                   	int3
  66b84a:	cc                   	int3
  66b84b:	cc                   	int3
  66b84c:	cc                   	int3
  66b84d:	cc                   	int3
  66b84e:	cc                   	int3
  66b84f:	cc                   	int3
  66b850:	8b 0d a8 87 8f 00    	mov    ecx,DWORD PTR ds:0x8f87a8
  66b856:	85 c9                	test   ecx,ecx
  66b858:	b8 a0 87 8f 00       	mov    eax,0x8f87a0
  66b85d:	74 12                	je     0x66b871
  66b85f:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  66b863:	39 08                	cmp    DWORD PTR [eax],ecx
  66b865:	74 0c                	je     0x66b873
  66b867:	8b 50 24             	mov    edx,DWORD PTR [eax+0x24]
  66b86a:	83 c0 1c             	add    eax,0x1c
  66b86d:	85 d2                	test   edx,edx
  66b86f:	75 f2                	jne    0x66b863
  66b871:	33 c0                	xor    eax,eax
  66b873:	c3                   	ret
  66b874:	cc                   	int3
  66b875:	cc                   	int3
  66b876:	cc                   	int3
  66b877:	cc                   	int3
  66b878:	cc                   	int3
  66b879:	cc                   	int3
  66b87a:	cc                   	int3
  66b87b:	cc                   	int3
  66b87c:	cc                   	int3
  66b87d:	cc                   	int3
  66b87e:	cc                   	int3
  66b87f:	cc                   	int3
  66b880:	8b 0d a8 87 8f 00    	mov    ecx,DWORD PTR ds:0x8f87a8
  66b886:	85 c9                	test   ecx,ecx
  66b888:	b8 a0 87 8f 00       	mov    eax,0x8f87a0
  66b88d:	74 12                	je     0x66b8a1
  66b88f:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  66b893:	39 08                	cmp    DWORD PTR [eax],ecx
  66b895:	74 10                	je     0x66b8a7
  66b897:	8b 50 24             	mov    edx,DWORD PTR [eax+0x24]
  66b89a:	83 c0 1c             	add    eax,0x1c
  66b89d:	85 d2                	test   edx,edx
  66b89f:	75 f2                	jne    0x66b893
  66b8a1:	b8 20 33 8a 00       	mov    eax,0x8a3320
  66b8a6:	c3                   	ret
  66b8a7:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  66b8aa:	c3                   	ret
  66b8ab:	cc                   	int3
  66b8ac:	cc                   	int3
  66b8ad:	cc                   	int3
  66b8ae:	cc                   	int3
  66b8af:	cc                   	int3
