# anti-aliased Kirchhoff migration.
#
# < in.H Aamig vel=1.5 adj=1 [n2=] > out.H
#
#	adj=1 is migration.
#	adj=0 is modeling.
#%
integer nt, nx, nv, adj, inv
from history:	integer n1 : nt
from history:	integer n2 : nx
from par:	integer adj=1, inv=0
allocate:	real data(nt,nx), model(nt,nx), slow(nt)

subroutine doit( nt,nx, slow, model, data)
integer it,nt, nx, adj, task
real data(nt,nx), model(nt,nx), slow(nt), antialias, vel, o1,d1,d2
from history:	real o1,d1, d2
from par:	real vel=1.5, antialias=1.
from par:	integer adj=0
do it= 1, nt
	slow(it) = 1./ vel
if( adj == 0)
	call sreed( 'in', model, nt*nx*4)
else
	call sreed( 'in',  data, nt*nx*4)

	call aamig( adj, 0, slow, antialias, o1,d1,d2, nt,nx, model, data)

call hclose()
if( adj == 0)
	call srite( 'out',  data, nt*nx*4)
else
	call srite( 'out', model, nt*nx*4)
return; end
