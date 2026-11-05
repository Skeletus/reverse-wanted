
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

004cfce0 <.text+0xcece0>:
  4cfce0:	8b 54 24 04          	mov    0x4(%esp),%edx
  4cfce4:	8b 44 24 0c          	mov    0xc(%esp),%eax
  4cfce8:	89 51 08             	mov    %edx,0x8(%ecx)
  4cfceb:	89 41 10             	mov    %eax,0x10(%ecx)
  4cfcee:	8b 44 24 08          	mov    0x8(%esp),%eax
  4cfcf2:	8d 51 04             	lea    0x4(%ecx),%edx
  4cfcf5:	52                   	push   %edx
  4cfcf6:	89 41 0c             	mov    %eax,0xc(%ecx)
  4cfcf9:	e8 22 f8 ff ff       	call   0x4cf520
  4cfcfe:	c2 0c 00             	ret    $0xc
  4cfd01:	cc                   	int3
  4cfd02:	cc                   	int3
  4cfd03:	cc                   	int3
  4cfd04:	cc                   	int3
  4cfd05:	cc                   	int3
  4cfd06:	cc                   	int3
  4cfd07:	cc                   	int3
  4cfd08:	cc                   	int3
  4cfd09:	cc                   	int3
  4cfd0a:	cc                   	int3
  4cfd0b:	cc                   	int3
  4cfd0c:	cc                   	int3
  4cfd0d:	cc                   	int3
  4cfd0e:	cc                   	int3
  4cfd0f:	cc                   	int3
  4cfd10:	6a ff                	push   $0xffffffff
  4cfd12:	68 98 c7 86 00       	push   $0x86c798
  4cfd17:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  4cfd1d:	50                   	push   %eax
  4cfd1e:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  4cfd25:	83 ec 14             	sub    $0x14,%esp
  4cfd28:	8b 44 24 24          	mov    0x24(%esp),%eax
  4cfd2c:	56                   	push   %esi
  4cfd2d:	57                   	push   %edi
  4cfd2e:	33 ff                	xor    %edi,%edi
  4cfd30:	57                   	push   %edi
  4cfd31:	57                   	push   %edi
  4cfd32:	8b f1                	mov    %ecx,%esi
  4cfd34:	50                   	push   %eax
  4cfd35:	68 cd ed 73 34       	push   $0x3473edcd
  4cfd3a:	89 7e 08             	mov    %edi,0x8(%esi)
  4cfd3d:	89 7e 0c             	mov    %edi,0xc(%esi)
  4cfd40:	89 06                	mov    %eax,(%esi)
  4cfd42:	e8 89 62 f8 ff       	call   0x455fd0
  4cfd47:	83 c4 08             	add    $0x8,%esp
  4cfd4a:	50                   	push   %eax
  4cfd4b:	8d 4c 24 14          	lea    0x14(%esp),%ecx
  4cfd4f:	e8 2c 26 f8 ff       	call   0x452380
  4cfd54:	57                   	push   %edi
  4cfd55:	68 23 cd 53 15       	push   $0x1553cd23
  4cfd5a:	8d 4c 24 10          	lea    0x10(%esp),%ecx
  4cfd5e:	89 7c 24 2c          	mov    %edi,0x2c(%esp)
  4cfd62:	e8 a9 4a f8 ff       	call   0x454810
  4cfd67:	3b c7                	cmp    %edi,%eax
  4cfd69:	75 0a                	jne    0x4cfd75
  4cfd6b:	6a 04                	push   $0x4
  4cfd6d:	e8 3e 6c 15 00       	call   0x6269b0
  4cfd72:	83 c4 04             	add    $0x4,%esp
  4cfd75:	8b 0d a8 1f 91 00    	mov    0x911fa8,%ecx
  4cfd7b:	8b 89 88 00 00 00    	mov    0x88(%ecx),%ecx
  4cfd81:	8b 00                	mov    (%eax),%eax
  4cfd83:	50                   	push   %eax
  4cfd84:	83 c1 04             	add    $0x4,%ecx
  4cfd87:	e8 f4 d5 f8 ff       	call   0x45d380
  4cfd8c:	8b 40 08             	mov    0x8(%eax),%eax
  4cfd8f:	57                   	push   %edi
  4cfd90:	68 f5 27 8c ad       	push   $0xad8c27f5
  4cfd95:	8d 4c 24 10          	lea    0x10(%esp),%ecx
  4cfd99:	89 46 04             	mov    %eax,0x4(%esi)
  4cfd9c:	e8 6f 4a f8 ff       	call   0x454810
  4cfda1:	3b c7                	cmp    %edi,%eax
  4cfda3:	75 0a                	jne    0x4cfdaf
  4cfda5:	6a 04                	push   $0x4
  4cfda7:	e8 04 6c 15 00       	call   0x6269b0
  4cfdac:	83 c4 04             	add    $0x4,%esp
  4cfdaf:	66 8b 00             	mov    (%eax),%ax
  4cfdb2:	57                   	push   %edi
  4cfdb3:	66 89 46 10          	mov    %ax,0x10(%esi)
  4cfdb7:	66 89 46 12          	mov    %ax,0x12(%esi)
  4cfdbb:	8b 0d c8 20 91 00    	mov    0x9120c8,%ecx
  4cfdc1:	6a 01                	push   $0x1
  4cfdc3:	e8 08 62 f9 ff       	call   0x465fd0
  4cfdc8:	3b c7                	cmp    %edi,%eax
  4cfdca:	74 0d                	je     0x4cfdd9
  4cfdcc:	8b 56 04             	mov    0x4(%esi),%edx
  4cfdcf:	52                   	push   %edx
  4cfdd0:	8b c8                	mov    %eax,%ecx
  4cfdd2:	e8 79 0e fe ff       	call   0x4b0c50
  4cfdd7:	eb 02                	jmp    0x4cfddb
  4cfdd9:	33 c0                	xor    %eax,%eax
  4cfddb:	8d 48 04             	lea    0x4(%eax),%ecx
  4cfdde:	89 46 08             	mov    %eax,0x8(%esi)
  4cfde1:	51                   	push   %ecx
  4cfde2:	8b c8                	mov    %eax,%ecx
  4cfde4:	89 78 10             	mov    %edi,0x10(%eax)
  4cfde7:	89 78 08             	mov    %edi,0x8(%eax)
  4cfdea:	89 78 0c             	mov    %edi,0xc(%eax)
  4cfded:	e8 2e f7 ff ff       	call   0x4cf520
  4cfdf2:	8d 4c 24 08          	lea    0x8(%esp),%ecx
  4cfdf6:	c7 44 24 24 ff ff ff 	movl   $0xffffffff,0x24(%esp)
  4cfdfd:	ff 
  4cfdfe:	e8 2d a6 f8 ff       	call   0x45a430
  4cfe03:	8b 4c 24 1c          	mov    0x1c(%esp),%ecx
  4cfe07:	5f                   	pop    %edi
  4cfe08:	8b c6                	mov    %esi,%eax
  4cfe0a:	5e                   	pop    %esi
  4cfe0b:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  4cfe12:	83 c4 20             	add    $0x20,%esp
  4cfe15:	c2 04 00             	ret    $0x4
  4cfe18:	cc                   	int3
  4cfe19:	cc                   	int3
  4cfe1a:	cc                   	int3
  4cfe1b:	cc                   	int3
  4cfe1c:	cc                   	int3
  4cfe1d:	cc                   	int3
  4cfe1e:	cc                   	int3
  4cfe1f:	cc                   	int3
  4cfe20:	51                   	push   %ecx
  4cfe21:	53                   	push   %ebx
  4cfe22:	55                   	push   %ebp
  4cfe23:	8b 6c 24 10          	mov    0x10(%esp),%ebp
  4cfe27:	56                   	push   %esi
  4cfe28:	57                   	push   %edi
  4cfe29:	8b f9                	mov    %ecx,%edi
  4cfe2b:	8d 77 08             	lea    0x8(%edi),%esi
  4cfe2e:	c7 44 24 10 02 00 00 	movl   $0x2,0x10(%esp)
  4cfe35:	00 
  4cfe36:	33 db                	xor    %ebx,%ebx
  4cfe38:	8b 0e                	mov    (%esi),%ecx
  4cfe3a:	3b cb                	cmp    %ebx,%ecx
  4cfe3c:	74 19                	je     0x4cfe57
  4cfe3e:	55                   	push   %ebp
  4cfe3f:	e8 2c d7 ff ff       	call   0x4cd570
  4cfe44:	8b 0e                	mov    (%esi),%ecx
  4cfe46:	38 59 20             	cmp    %bl,0x20(%ecx)
  4cfe49:	75 0c                	jne    0x4cfe57
  4cfe4b:	3b cb                	cmp    %ebx,%ecx
  4cfe4d:	74 06                	je     0x4cfe55
  4cfe4f:	8b 01                	mov    (%ecx),%eax
  4cfe51:	6a 01                	push   $0x1
  4cfe53:	ff 10                	call   *(%eax)
  4cfe55:	89 1e                	mov    %ebx,(%esi)
  4cfe57:	8b 44 24 10          	mov    0x10(%esp),%eax
  4cfe5b:	83 c6 04             	add    $0x4,%esi
  4cfe5e:	48                   	dec    %eax
  4cfe5f:	89 44 24 10          	mov    %eax,0x10(%esp)
  4cfe63:	75 d3                	jne    0x4cfe38
  4cfe65:	d9 44 24 1c          	flds   0x1c(%esp)
  4cfe69:	d8 0d e4 0d 89 00    	fmuls  0x890de4
  4cfe6f:	e8 0c 4d 2f 00       	call   0x7c4b80
  4cfe74:	66 01 47 12          	add    %ax,0x12(%edi)
  4cfe78:	66 39 5f 12          	cmp    %bx,0x12(%edi)
  4cfe7c:	0f 8d b5 00 00 00    	jge    0x4cff37
  4cfe82:	66 8b 4f 10          	mov    0x10(%edi),%cx
  4cfe86:	66 89 4f 12          	mov    %cx,0x12(%edi)
  4cfe8a:	8b 47 08             	mov    0x8(%edi),%eax
  4cfe8d:	83 ce ff             	or     $0xffffffff,%esi
  4cfe90:	3b c3                	cmp    %ebx,%eax
  4cfe92:	75 02                	jne    0x4cfe96
  4cfe94:	33 f6                	xor    %esi,%esi
  4cfe96:	39 5f 0c             	cmp    %ebx,0xc(%edi)
  4cfe99:	75 07                	jne    0x4cfea2
  4cfe9b:	be 01 00 00 00       	mov    $0x1,%esi
  4cfea0:	eb 09                	jmp    0x4cfeab
  4cfea2:	83 fe ff             	cmp    $0xffffffff,%esi
  4cfea5:	0f 84 8c 00 00 00    	je     0x4cff37
  4cfeab:	8b                   	.byte 0x8b
  4cfeac:	0d                   	.byte 0xd
  4cfead:	c8                   	.byte 0xc8
  4cfeae:	20                   	.byte 0x20
  4cfeaf:	91                   	xchg   %eax,%ecx
