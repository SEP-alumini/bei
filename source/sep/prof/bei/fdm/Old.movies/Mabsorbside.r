# The program calculate the wave field of a spherical wave with the source
#   at x0= xmax/2  z0= -zmax/2
#implicit undefined (a-z)
complex cd(48),q(48),aa,a,b,c,cshift
real p(96,48,1),phase,pi2,dx,dz,v,z0,x0,dt,dw,lambda,w,wov,x
integer ix,nx,iz,nz,iw,nw,it,nt,outfd,output
complex a1,a2,b1,b2,endl,endr
call initpar()

outfd = output()
nt=12; nx=48; nz=96; dx=2; dz=1; pi2=2.*3.141592
v=1; lambda=nz*dz/4; dw=v*pi2/lambda; dt=pi2/(nt*dw); nw=4
nt=1
call putch('n1','i',nz); call putch('n2','i',nx); call putch('n3','i',nt);
# For plotting:
call putch('xras','i',16); call putch('tras','i',8); call putch('gpow','i',1); 
call hclose()

do iw = 1,nw {					# superimpose nw frequencies
	w =  iw*dw; wov = w/v			# frequency / velocity
	x0 = nx*dx/2; z0 = nz*dz/2
	do ix = 1,nx {				# initial conditions for a
		x = ix*dx-x0;			# collapsing spherical wave
		phase = wov*sqrt(z0**2+x**2)
		q(ix) = cexp(cmplx(0.,phase))
		}
	aa = (0.,1.)*dz/(4.*dx**2*wov) 	# tridiagonal matrix coefficients
	a =1./6.-aa; b = 1.+2.*aa-1./3.;  c =1./6.-aa # add 1/6

	do iz = 1,nz {				# extrapolation in depth
		do ix = 2,nx-1			# diffraction term
cd(ix) = (1./6.+aa)*q(ix+1)+(1.-2.*aa-1./3.)*q(ix)+(1./6.+aa)*q(ix-1)

cd(1) = (1./6.+aa)*q(2)+(1.-2.*aa-1./3.)*q(1)+(1./6.+aa)*a1*q(1)
cd(nx)=(1./6.+aa)*q(nx-1)+(1.-2.*aa-1./3.)*q(nx)+(1./6.+aa)*a2*q(nx)
		
	a1=2.*q(2)*conjg(q(3))
	b1= q(2)*conjg(q(2))+q(3)*conjg(q(3)) 
	if(b1==(0.,0.)) {a1=(0.,0.)}	
	else{a1=a1/b1}
	if(aimag(a1)<0.){a1=conjg(a1)}
	
	a2=2.*q(nx-1)*conjg(q(nx-2))
	b2= q(nx-1)*conjg(q(nx-1))+q(nx-2)*conjg(q(nx-2)) 
	if(b2==(0.,0.)) {a2=(0.,0.)}
	else{a2=a2/b2}
	if(aimag(a2)<0.){a2=conjg(a2)}
		a2=1.    #zero slope at right-side
		endl=c*a1+b        
		endr=a*a2+b       
		call ctris(nx,endl,a,b,c,endr,cd,q)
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
