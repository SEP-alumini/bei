# This program calculate a plane wave with the angle of 15 degrees
#implicit undefined (a-z)
complex cd(48),q(48),aa,a,b,c,cshift
real p(96,48,1),phase,pi2,dx,dz,v,dt,dw,lambda,w,wov,x,sine

integer ix,nx,iz,nz,iw,nw,it,nt,outfd,output
call initpar()

outfd = output()
nt=12; nx=48; nz=96; dx=2; dz=1; pi2=2.*3.141592
v=1; lambda=nz*dz/4; dw=v*pi2/lambda; dt=pi2/(nt*dw); nw=4
nt=1
call putch('n1','i',nz); call putch('n2','i',nx); call putch('n3','i',nt);
# For plotting:
call putch('xras','i',16); call putch('tras','i',8); call putch('gpow','i',1); 
call hclose()

sine=sin(15.*pi2/360.)
do iw = 1,nw {					# superimpose nw frequencies
	w =  iw*dw; wov = w/v			# frequency / velocity
	
	do ix = 1,nx {				# initial conditions for a
		x = ix*dx			# plane wave with angle of 15
		phase = wov*x*sine		# degrees
		q(ix) = cexp(cmplx(0.,phase))
		}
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

