# simple stack and its adjoint.
# nearest neighbor interpolation.
#
# < in.H Stack1 vel=1.5 adj=0 [n2=] > out.H
#
#	adj=0 is modeling.
#	Long-existing tetch bug being worked on now.
#%
integer nt, nx, nv, inv, adj, conj
from history:	integer n1 : nt
from param:	integer adj=0, inv=0
		conj = adj



if(conj==0) {   
        if(hetch('n2','i',nv).eq.0)     call erexit('hetch n2:nv')
        if(getch('n2','i',nx).eq.0)     nx=20
        call putch('nx = n2','i',nx)
        }
else {
        if(hetch('n2','i',nx).eq.0)     call erexit('hetch n2:nx')
        if(getch('n2','i',nv).eq.0)     nv=1
        call putch('nv = n2','i',nv)
        }


allocate:	real gather(nt,nx), stack(nt), slow(nt)

subroutine doit( nt,nx, slow, gather, stack)
integer i1,nt, nx, adj
real gather(nt,nx), stack(nt), slow(nt), vel, o1,d1,o2,d2
from history:	real o1,d1, o2, d2
from param:	real vel=1.5
from param:	integer adj=0
do i1=1,nt
	slow(i1) = 1./ vel
call hclose()
if( adj != 0)
	call sreed( 'in', gather, nt*nx*4)
else
	call sreed( 'in',  stack, nt*4)

call stack0( adj, 0, slow, o1,d1,o2,d2, nt,nx, stack, gather)

if( adj != 0)
	call srite( 'out',  stack, nt*4)
else
	call srite( 'out', gather, nt*nx*4)
return; end

