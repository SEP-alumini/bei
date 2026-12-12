# This is a wave field extrapolation program of 45 degrees with reevaluating
#  the second derivitative of q with respect to x -- 1/6 trick!
#implicit undefined (a-z)
complex cd(48),q(48),aa,a,b,c,cshift
real p(96,48,1),phase,pi2,dx,dz,v,z0,x0,dt,dw,lambda,w,wov,x,bb
integer ix,nx,iz,nz,iw,nw,it,nt,outfd,output
call initpar()

outfd = output()
nt=12; nx=48; nz=96; dx=2; dz=1; pi2=2.*3.141592
v=1; lambda=nz*dz/8; dw=v*pi2/lambda; dt=pi2/(nt*dw); nw=4
nt=1
call putch('n1','i',nz); call putch('n2','i',nx); call putch('n3','i',nt);
# For plotting:
call putch('xras','i',16); call putch('tras','i',8); call putch('gpow','i',1); 
call hclose()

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
	a =1./6.+bb-aa; b = 1.+2.*aa-bb*2.-1./3.;  c =1./6.+bb-aa # add 1/6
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
do it=1,nt
	do ix=1,nx
		call rite(outfd, p(1,ix,it), nz*4)
call exit(0);		end

