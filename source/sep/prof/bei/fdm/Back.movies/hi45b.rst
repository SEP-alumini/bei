#       Finite Difference wave movie
#  		Use the 1/6 trick!
#%
integer nt,nx,nz, nw, nlam
real dx,dz,v
from par: integer n3:nt=12, n2:nx=48, n1:nz=96,  nw=4, nlam=8
from par:       real dx=2, dz=1, v=1
allocate: real p(nz,nx,nt)
allocate: complex cd(nx), q(nx)
call hclose()

subroutine wavemovie( nt, nx, nz, nw, nlam, dx,dz,v, p, cd, q)
integer it,nt,ix,nx,iz,nz,iw,nw, nlam
real dx,dz,v, phase,pi2,z0,x0,dt,dw,lambda,w,wov,x, p(nz,nx,nt)
real bb, sixth
complex aa,a,b,c,cshift, cd(nx),q(nx)

lambda=nz*dz/nlam;  pi2=2.*3.141592; dw=v*pi2/lambda;  dt=pi2/(nt*dw)
x0 = nx*dx/3; z0 = nz*dz/2
call null( p, nz*nx*nt)
sixth = 1/6.


do iw = 1,nw {					# superimpose nw frequencies
	w =  iw*dw; wov = w/v			# frequency / velocity
	x0 = nx*dx/3; z0 = nz*dz/2
	do ix = 1,nx {				# initial conditions for a
		x = ix*dx-x0;			# collapsing spherical wave
		phase = -wov*sqrt(z0**2+x**2)
		q(ix) = cexp(cmplx(0.,phase))
		}
	aa = (0.,1.)*dz/(4.*dx**2*wov) 		# tridiagonal matrix coefficients
	bb=1/(2.*wov*dx)**2			# add the third derivative term

	a =sixth+bb-aa
	c =sixth+bb-aa 
	b = 1. + 2.*aa - bb*2. - 2*sixth

	do iz = 1,nz {				# extrapolation in depth
		do ix = 2,nx-1			# diffraction term
cd(ix) = (1./6.+bb+aa)*q(ix+1)+(1.-2.*aa-2.*bb-1./3.)*q(ix)+(1./6.+bb+aa)*q(ix-1)
		cd(1) = 0.;      cd(nx) = 0.
		call ctris(nx,-a,a,b,c,-c,cd,q)
			# Solves complex tridiagonal equations
		cshift = cexp(cmplx(0.,wov*dz))
		do ix = 1,nx			# shifting term
			q(ix) = q(ix) * cshift
		do it=1,nt {			# evolution in time
			cshift = cexp(cmplx(0.,-w*it*dt))
			do ix = 1,nx
				p(iz,ix,it) = p(iz,ix,it)+q(ix)*cshift
			}
		}
	}
call srite('out', p, nz*nx*nt*4)
return;         end

