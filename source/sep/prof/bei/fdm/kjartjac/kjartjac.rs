#%  Migration in the (omega,x,z)-domain
subroutine kjartjac()
real p(48,64), pi, alpha, dt, dtau, dw, w0, omega
complex cp(48,64), cd(48), ce(48), cf(48), aa, a, b, c, cshift
integer ix, nx, iz, nz, iw, nw, it, nt, esize
nt= 64;   nz= nt;    nx= 48;      pi= 3.141592
dt= 1.;   dtau= 1.;  w0=-pi/dt;	  dw= 2*pi/(dt*nt);    nw= nt/2;
alpha = .25					#  alpha = v*v*dtau/(4*dx*dx)
do iz= 1, nz { do ix=1,nx { p(ix,iz) = 0.;    cp(ix,iz)=0. }}
do it= nt/3, nt, nt/4{
	do ix= 1, 4				# Broadened impulse source
		{ cp(ix,it) = (5.-ix);     cp(ix,it+1) = (5.-ix) }}
call ft2axis( 0, 1., nx,nt, cp)
do iz= 1, nz {
do iw= 2, nw {    omega = w0 + dw*(iw-1)
	aa = - alpha /( (0.,-1.)*omega )
	a = -aa;      b = 1.+2.*aa;      c = -aa
	do ix= 2, nx-1
		cd(ix) = aa*cp(ix+1,iw) + (1.-2.*aa)*cp(ix,iw) + aa*cp(ix-1,iw)
	cd(1) = 0.;      cd(nx) = 0.
	call ctris( nx, -a, a, b, c, -c, cd, cp(1,iw))
	cshift = cexp( cmplx( 0.,-omega*dtau))
	do ix= 1, nx
		cp(ix,iw) = cp(ix,iw) * cshift
	do ix= 1, nx
		p(ix,iz) = p(ix,iz)+cp(ix,iw)	# p(t=0) = Sum P(omega)
	}}
esize=4
to history:	integer n1:nx, n2:nz, esize
call srite( 'out', p, nx*nz*4 )
call hclose()
return;	end
