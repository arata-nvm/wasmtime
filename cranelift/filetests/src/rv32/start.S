# Calls `f` with the arguments set up by `set_args` and writes `a0` and `a1` to stdout as 8 bytes.
    .globl _start
_start:
    call set_args
    call f
    addi sp, sp, -16
    sw a0, 0(sp)
    sw a1, 4(sp)
    li a0, 1        # stdout
    mv a1, sp
    li a2, 8
    li a7, 64       # write
    ecall
    li a0, 0
    li a7, 93       # exit
    ecall
