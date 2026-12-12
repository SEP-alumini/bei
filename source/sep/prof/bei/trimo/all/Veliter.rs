# Velocity transform
#
# < in.H Veltran adj=1 antialias=1. > out.H
#
#	adj=1  is velocity analysis
#	adj=0  is modeling.
#%
integer nt, nx, ns, adj, inv
from history:	integer n1 : nt
from history:	integer nx=20, ns=20
from par:	integer adj=0, inv=0
allocate:	real data(nt,nx), model(nt,ns)

subroutine doit( adj, inv, nt,nx, ns, model, data)
integer nt, nx, ns, n2, adj, inv
real data(nt,nx), model(nt,ns)
real  antialias, o1,d1, o2,d2, x0,dx, s0,ds
from par:	real antialias=1.
from either:	real x0,dx, s0,ds
from history:	real o1,d1
if( adj == 0) {
	call sreed( 'in', model, nt*ns*4)
	call putch('label2','s','distance(km)')
	n2 = nx;	o2 = x0;	d2 = dx
	}
else	{
	call sreed( 'in',  data, nt*nx*4)
	call putch('label2','s','slowness(sec/km)')
	n2 = ns;	o2 = s0;	d2 = ds
	}
to history:	real o2, d2
to history:	integer n2

call veltran(adj,0,1,antialias, o1,d1,x0,dx,s0,ds, nt,nx,ns, model, data)

call hclose(0)
if( adj == 0)
	call srite( 'out',  data, nt*nx*4)
else
	call srite( 'out', model, nt*ns*4)
return; end
