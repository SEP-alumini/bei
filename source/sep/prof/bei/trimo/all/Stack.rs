# simple stack and its conjugate.
# nearest neighbor interpolation.
#
# < in.H Main {boxmo,trimo}=1 vel=1.5 adj=0 [n2=] > out.H
#
#	adj=1 is modeling.
#	adj=0 is stacking
#%
integer nt, nx, nv, adj, inv
from history:	integer n1 : nt
from par:	integer adj=0, inv=0
#from conj:	integer n2 : nv=1 : nx=15
if(adj==inv) {
        if(hetch('n2','i',nv).eq.0)     call erexit('hetch n2:nv')
        if(getch('n2','i',nx).eq.0)     nx=15
        call putch('nx = n2','i',nx)
        }
else {
        if(hetch('n2','i',nx).eq.0)     call erexit('hetch n2:nx')
        if(getch('n2','i',nv).eq.0)     nv=1
        call putch('nv = n2','i',nv)
        }
allocate:	real gather(nt,nx), stack(nt), slow(nt)

subroutine doit( nt,nx, slow, gather, stack)
integer it,nt, nx, adj, task
real gather(nt,nx), stack(nt), slow(nt), antialias, vel, o1,d1,o2,d2
from history:	real o1,d1, o2, d2
from par:	real vel=1.5, antialias=1.
from par:	integer adj=0
do it= 1, nt
	slow(it) = 1./ vel
call hclose()
if( adj == 0)
	call sreed( 'in',  stack, nt*4)
else
	call sreed( 'in', gather, nt*nx*4)

if( (getch( 'boxmo0', 'i', task) !=0) ||
    (getch( 'boxmo1', 'i', task) !=0)  )
   call boxstack( adj, 0, slow, antialias, o1,d1,o2,d2, nt,nx, stack, gather)
else
if( (getch( 'trimo0', 'i', task) !=0) ||
    (getch( 'trimo1', 'i', task) !=0)  )
   call tristack( adj, 0, slow, antialias, o1,d1,o2,d2, nt,nx, stack, gather)
else
	call erexit('Main: task not recognized')

if( adj == 0)
	call srite( 'out', gather, nt*nx*4)
else
	call srite( 'out',  stack, nt*4)
return; end
