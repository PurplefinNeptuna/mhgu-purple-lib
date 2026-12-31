/* Detour of the start menu's submenu y setter `0x62cb68`(submenu object, y in s0). The game passes the float in s0
 * (hard float), which the soft-float plugin can't receive. Gives its bits to submenu_y(bits), which returns the bits
 * to use in r0 and the original in r1, then jumps to the original with the object back in r0. The setter overwrites
 * r1 first and reads no other argument.
 */
.pushsection .text.submenu_y_tap,"ax",%progbits
.arm
.fpu crypto-neon-fp-armv8
.align 2
.global submenu_y_tap
.type submenu_y_tap,%function
submenu_y_tap:
    push {r0, lr}
    vmov r0, s0
    bl submenu_y
    vmov s0, r0
    mov ip, r1
    pop {r0, lr}
    bx ip
.popsection
