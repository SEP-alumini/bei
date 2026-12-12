# Velocity transform
#
# < in.H Veltran adj=1 psun=1 antialias=1. > out.H
#
#	adj=1  is velocity analysis
#	adj=0  is modeling.
#	psun=1	use pseudo unitary scaling sqrt(x*s)
#	psun=0	modeling.
#%
integer nt, nx, ns, adj, inv
from history:	integer n1 : nt
from history:	integer nx=20, ns=20
from par:	integer adj=0, inv=0
allocate:	real data(nt,nx), model(nt,ns)

subroutine doit( adj, inv, nt,nx, ns, model, data)
integer nt, nx, is, ns, n2, adj, inv, psun
real data(nt,nx), model(nt,ns)
real  antialias, o1,d1, o2,d2, x0,dx, s0,ds, s02
from par:	integer psun=1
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

is = 1.5 + (1./1.5-s0)/ds;	s02 = (s0 + ds*(is-1)) ** 2

call veltran( adj, 0, psun, s02, antialias, _
		o1,d1,x0,dx,s0,ds, nt,nx,ns, model, data)

call hclose(0)
if( adj == 0)
	call srite( 'out',  data, nt*nx*4)
else
	call srite( 'out', model, nt*ns*4)
return; end
