
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006829d0 <.text+0x2819d0>:
  6829d0:	8b 44 24 04          	mov    0x4(%esp),%eax
  6829d4:	81 38 27 40 03 00    	cmpl   $0x34027,(%eax)
  6829da:	0f 85 a2 00 00 00    	jne    0x682a82
  6829e0:	56                   	push   %esi
  6829e1:	8d 70 17             	lea    0x17(%eax),%esi
  6829e4:	a1 60 58 92 00       	mov    0x925860,%eax
  6829e9:	83 e6 f0             	and    $0xfffffff0,%esi
  6829ec:	85 c0                	test   %eax,%eax
  6829ee:	74 0e                	je     0x6829fe
  6829f0:	8b ce                	mov    %esi,%ecx
  6829f2:	e8 99 01 ff ff       	call   0x672b90
  6829f7:	b8 01 00 00 00       	mov    $0x1,%eax
  6829fc:	5e                   	pop    %esi
  6829fd:	c3                   	ret
  6829fe:	8a 46 0e             	mov    0xe(%esi),%al
  682a01:	84 c0                	test   %al,%al
  682a03:	75 1b                	jne    0x682a20
  682a05:	33 c0                	xor    %eax,%eax
  682a07:	66 39 46 0c          	cmp    %ax,0xc(%esi)
  682a0b:	c6 46 0e 01          	movb   $0x1,0xe(%esi)
  682a0f:	7e 0f                	jle    0x682a20
  682a11:	8d 4e 34             	lea    0x34(%esi),%ecx
  682a14:	0f bf 56 0c          	movswl 0xc(%esi),%edx
  682a18:	40                   	inc    %eax
  682a19:	83 c1 40             	add    $0x40,%ecx
  682a1c:	3b c2                	cmp    %edx,%eax
  682a1e:	7c f4                	jl     0x682a14
  682a20:	e8 eb 62 06 00       	call   0x6e8d10
  682a25:	84 c0                	test   %al,%al
  682a27:	74 52                	je     0x682a7b
  682a29:	57                   	push   %edi
  682a2a:	33 ff                	xor    %edi,%edi
  682a2c:	e8 bf 63 06 00       	call   0x6e8df0
  682a31:	83 f8 01             	cmp    $0x1,%eax
  682a34:	75 02                	jne    0x682a38
  682a36:	8b f8                	mov    %eax,%edi
  682a38:	a1 00 e0 91 00       	mov    0x91e000,%eax
  682a3d:	85 c0                	test   %eax,%eax
  682a3f:	74 0c                	je     0x682a4d
  682a41:	83 b8 60 19 00 00 01 	cmpl   $0x1,0x1960(%eax)
  682a48:	75 03                	jne    0x682a4d
  682a4a:	83 cf 04             	or     $0x4,%edi
  682a4d:	a1 34 2b 98 00       	mov    0x982b34,%eax
  682a52:	85 c0                	test   %eax,%eax
  682a54:	74 16                	je     0x682a6c
  682a56:	81 cf 00 00 08 00    	or     $0x80000,%edi
  682a5c:	57                   	push   %edi
  682a5d:	8b ce                	mov    %esi,%ecx
  682a5f:	e8 6c fe ff ff       	call   0x6828d0
  682a64:	5f                   	pop    %edi
  682a65:	b8 01 00 00 00       	mov    $0x1,%eax
  682a6a:	5e                   	pop    %esi
  682a6b:	c3                   	ret
  682a6c:	81 cf 00 00 04 00    	or     $0x40000,%edi
  682a72:	57                   	push   %edi
  682a73:	8b ce                	mov    %esi,%ecx
  682a75:	e8 56 fe ff ff       	call   0x6828d0
  682a7a:	5f                   	pop    %edi
  682a7b:	b8 01 00 00 00       	mov    $0x1,%eax
  682a80:	5e                   	pop    %esi
  682a81:	c3                   	ret
  682a82:	33 c0                	xor    %eax,%eax
  682a84:	c3                   	ret
  682a85:	cc                   	int3
  682a86:	cc                   	int3
  682a87:	cc                   	int3
  682a88:	cc                   	int3
  682a89:	cc                   	int3
  682a8a:	cc                   	int3
  682a8b:	cc                   	int3
  682a8c:	cc                   	int3
  682a8d:	cc                   	int3
  682a8e:	cc                   	int3
  682a8f:	cc                   	int3
