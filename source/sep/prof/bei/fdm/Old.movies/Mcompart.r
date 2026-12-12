# The program calculate the wave field of a spherical wave with the source
#   at x0= xmax/2  z0=0. 
#implicit undefined (a-z)
complex cd(48),q(48),aa,a,b,c,cshift
real p(96,48,1),pi2,dx,dz,v,z0,x0,dt,dw,lambda,w,wov
integer ix,nx,iz,nz,kx,iw,nw,it,nt,outfd,output,lag
call initpar()

outfd = output()
nt=12; nx=48; nz=96; dx=2; dz=1; pi2=2.*3.141592
v=1; lambda=nz*dz/4; dw=v*pi2/lambda; dt=pi2/(12*dw); nw=4
nt=1
call fetch('nw','i',nw)
call putch('nw','i',nw)
lag=0
call fetch('lag','i',lag)
call putch('lag','i',lag)
call putch('n1','i',nz); call putch('n2','i',nx); call putch('n3','i',nt);
# For plotting:
call putch('xras','i',16); call putch('tras','i',8); call putch('gpow','i',1); 
call hclose()

do iw = 1,nw {					# superimpose nw frequencies
	w =  ( iw + lag ) * dw; wov = w/v			# frequency / velocity
	x0 = nx*dx/2; z0 =0.
	do ix=1,nx
		q(ix)=(0.,0.)

		kx=x0/dx
		q(kx) = cmplx(1.,0.)         #point source at (x0,0.)
	aa = (0.,1.)*dz/(4.*dx**2*wov) 		# tridiagonal matrix coefficients
	a = -aa;      b = 1.+2.*aa;      c = -aa
	do iz = 1,nz {				# extrapolation in depth
		do ix = 2,nx-1			# diffraction term
			cd(ix) = aa*q(ix+1) + (1.-2.*aa)*q(ix) + aa*q(ix-1)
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
do it=1,nt
	do ix=1,nx
		call rite(outfd, p(1,ix,it), nz*4)
call exit(0);		end
