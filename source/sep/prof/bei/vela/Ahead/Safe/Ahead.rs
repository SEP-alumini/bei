# A head wave transform
#
# < in.H Ahead [options] n3=1 > out.H
#
# options:
#	a0=0.05,da=.01			a defined by:  v(z)  = v0 + a * z
#	v0=1.0, dv=0.025		v defind by:
#	conj=0  is modeling
#	conj=1  is velocity analysis
#	CDPtype=1  used when processing 3-axis
#%

integer         conj, CDPtype
integer         n1,n2,n3, na,nv, nt,nx
real		d1,d2,d3, da,dv, dt,dx
real		o1,o2,o3, a0,v0, t0,x0

from par:	integer conj=1
from history:	integer CDPtype=1, n3=1

if(conj == 0){
	from either:	integer nt=1000,	nx=24
	from either:	real	dt=0.004,	dx=.134
	from either:	real	t0=0.,		x0=.264
	from history:	integer n1:na=75,	n2:nv=100
	from history:	real	d1:da=0.015,	d2:dv=.0125
	from history:	real	o1:a0=0.05,	o2:v0=1.0
	}
else{
	from history:	integer n1:nt=1000,	n2:nx=24
	from history:	real	d1:dt=0.004,	d2:dx=.134
	from history:	real	o1:t0=0.,	o2:x0=.264
	from either:	integer na=75,		nv=100
	from either:	real	da=0.015,	dv=.0125
	from either:	real	a0=0.05,	v0=1.0
	}
#	      from conj:	integer n1:nt:na=250,   n2:nx:nv=48

if( conj == 0) {			# make headwaves
	call putch('label1','s','time(sec)')
	call putch('label2','s','distance(km)')
	n1 = nt;	o1 = t0;	d1 = dt
	n2 = nx;	o2 = x0;	d2 = dx
	}
else	{				# make (a,v)-space
	call putch('label1','s','alpha=dv/dz (1/sec)')
	call putch('label2','s','v0=velocity(km/s)')
	n1 = na;	o1 = a0;	d1= da
	n2 = nv;	o2 = v0;	d2= dv
	}

to history:	real    o1,o2, d1,d2
to history:	integer n1,n2

allocate:	real       modl( na, nv), data( nt, nx)
call hclose(0)

# Matt, I would avoid all unnecessary calculations above "subroutine doit".
# Above goes thru less rigorous type checking and puts greater dependence
# on our amateur saw preprocessor.

subroutine doit( conj, CDPtype,n3, modl,na,nv,da,dv,a0,v0,_
				   data,nt,nx,dt,dx,t0,x0 )
integer conj, CDPtype,n3, i3
integer nt,nx, nv,na
real 	dt,dx, dv,da
real 	t0,x0, v0,a0
real    modl( na, nv), data( nt, nx)
real 	x0p

do i3= 1, n3 {
	if( conj == 0)	call sreed( 'in', modl, na*nv*4)
	else		call sreed( 'in', data, nt*nx*4)

	x0p= x0 + (dx/CDPtype)*((i3-1)-((i3-1)/CDPtype)*CDPtype)

	call ahead( conj, a0,da,v0,dv, t0,dt,x0p,dx, modl,na,nv, data,nt,nx )

	if( conj == 0)	call srite( 'out', data, nt*nx*4)
	else		call srite( 'out', modl, na*nv*4)
	}
return; end


# ahead --- a head wave transform.
#
subroutine ahead( conj, a0,da,v0,dv, t0,dt,x0,dx, modl,na,nv, data,nt,nx )
integer it,ix,ia,iv,conj,                              na,nv,      nt,nx
real                    a0,da,v0,dv, t0,dt,x0,dx, modl(na,nv),data(nt,nx)
real a,v,t,x, arccosh
call conjnull(    conj,0,                         modl,na*nv, data,nt*nx)
do ix= 1, nx {  x = x0 + (ix-1) * dx
do ia= 1, na {  a = a0 + (ia-1) * da
do iv= 1, nv {  v = v0 + (iv-1) * dv

#	t  = Schwab( v, a, x)			# please fill in.
	t  = (1/a)*arccosh(1 + (a*x)**2 / (2*v**2))

	it = 1.5 + (t - t0) / dt
	if( it <= nt) {
		if( conj == 0 )
			data(it,ix) = data(it,ix) + modl(ia,iv) * abs(x)
		else
			modl(ia,iv) = modl(ia,iv) + data(it,ix) * abs(x)
		}
	}}}
return; end

real function arccosh( arg )
real arg

arccosh = log( arg + sqrt( arg**2 - 1))

return; end






