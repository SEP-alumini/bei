#% Test case for two-dimensional Fourier Transformation

subroutine doit()
integer it,nt,ix,nx,iw,i
complex cp(64,64),b(64)
real c(64)
real width, velocity, pi,t0, w0,d0,w,dt,dw,t

from par: real width=5., velocity=2.

nx = 64;	nt = 64;
call putch('n1','i',nt);	call putch('n2','i',nx)
call putch('esize','i',8)
call putch('label1','s','time'); call putch('label2','s','space')
call hclose()

width = width*.1
velocity = velocity*.1
pi=4.*atan(1.)
t0=6.
dt=1.

do it=1,nt
do ix=1,nx
	cp(it,ix)=cmplx(0.,0.)

do it=1,nt
	c(it)= 1./(sqrt(2.*pi)*width) * exp(-(it-t0)**2./(2.*width**2.))

do it=2,nt
	b(it)= c(it)-c(it-1)
	b(1) = 0.

call ft1axis( 0, 1., nt, 1, b)

w0 = -pi/dt;   dw = 2.*pi/(nt*dt)

do ix=33,64{ t = (ix-32.)/velocity - 1.
do iw= 1,nt{ w  = w0  + (iw-1) * dw
	     cp(iw,ix) = b(iw)*cexp(cmplx(0.,w*t))
	}}
do ix= 1,32{ t = (32.-ix)/velocity - 1.
do iw= 1,nt{ w  = w0  + (iw-1) * dw
	     cp(iw,ix) = b(iw)*cexp(cmplx(0.,w*t))
	}}

call ft1axis( 1,  1., nt, nx, cp)

do ix=33,64 {
	it = (ix-32)/velocity -5
	if( it > 0 )
	do i=1,it
		cp(i,ix) = cmplx(0.,0.)
		}
do ix=1,32 {
	it = (32-ix)/velocity -5
	if( it > 0 )
	do i=1,it
		cp(i,ix) = cmplx(0.,0.)
		}

do ix=1,nx
	call srite( 'out', cp(1,ix), 8*nt )
call exit(0);	end
