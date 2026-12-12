# Implicit heat-flow equation
real q(12),d(12)
nx=12; a = 8.;	write(6,'(/"a =",f5.2)') a;	alpha = .5*a
do ix= 1,6  {	q(ix) = 0.}	# Initial temperature step
do ix= 7,12 {	q(ix) = 1.}
do it= 1,4 {
	write(6,'(20f6.2)') (q(ix),ix=1,nx)
	d(1) = 0.;	d(nx) = 0.
	do ix= 2, nx-1
		d(ix) = q(ix) + alpha*(q(ix-1)-2.*q(ix)+q(ix+1))
	call rtris( nx, alpha, -alpha, (1.+2.*alpha), -alpha, alpha, d, q)
	}
call exit(0);	end
