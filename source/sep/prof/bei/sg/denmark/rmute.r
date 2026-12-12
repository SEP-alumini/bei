
# This is Ratfor
#integer input, output, reed, rite
integer fetch, infd, outfd, count
integer it,nt,ix,nx,ngap
real data(1000,96), rho, temp(1000), dx,dt,v
call initpar()
#call doc("/sep/usr/generic/rmain.r")
#infd = input()
#outfd= output()
count = fetch("n1 nt","i",nt)
if( count == 0 )
	call erexit("nt is required")
if( nt > 1000 )
	call erexit("dimension statement too small")
count = fetch("n2 nx","i",nx)
if( count == 0 )
	call erexit("nx is required")
if( nx > 96 )
	call erexit("dimension statement too small")
call putlin("early mute")
call putch("nt","i",nt);	call putch("nx","i",nx+1)
call hclose()					#close header, no more putch
do ix=1,nx
	call sreed( "in", data(1,ix), 4*nt )
#rho = .9
#count = fetch("rho","f",rho)
#do ix=1,nx {
#	do it=1,nt
#		temp(it) = 0.
#	do it=2,nt
#		temp(it) = rho*temp(it-1) + data(it,ix)
#	do it=1,nt
#		data(it,ix) = temp(it)
#	}
count = fetch("dt d1","f",dt)
count = fetch("dx d2","f",dx)
v = 1.;	count = fetch("v","f",v)
do ix=1,nx
	do it=1,nt
		if (abs(ix-25) > it*dt*v/dx )
			data(it,ix) = 0.
do ix=1,nx
	call srite( "out", data(1,ix), 4*nt )
stop
end
