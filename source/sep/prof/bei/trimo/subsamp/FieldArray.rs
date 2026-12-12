# Simulate field group
#%
integer n2,nt, nxin, nxout
from history:	integer n1:nt=600, n2:nxin=500
from par:	integer nxout=20
allocate:	real earth(nt,nxin), data(nt,nxout)

subroutine doit( nt,nxin,nxout,  earth,         data )
integer it,nt, i2,ix,                    nxin,           nxout
real                           earth(nt ,nxin), data(nt, nxout)
call putch('n2','i', nxout)
call hclose()
call sreed('in', earth, 4*nt*nxin)
do it= 1, nt {
	do i2=1, nxout
		data(it,i2)=0.
	do i2=1, nxin {
		ix = 1 + ((i2-1)*nxout)/nxin
		if( ix > nxout) call erexit('ix>nxout')
		data(it,ix)= data(it,ix) + earth(it,i2)
		}
	}
call srite( 'out', data, 4*nt*nxout )
call exit(0);	end
