# Gulf velocity function
#%
integer n1
from history:	integer n1
allocate:	real  vrms(n1)

subroutine doit( n1,vrms)
integer i,n1,n2,n3
real vrms(n1)
real alpha, beta, twater 
real vwater, d1
from history:	real d1
from par:	real	vwater=1475, alpha=400., beta=0.6, twater=0.15 
from par:	integer n2=1,n3=1
call hclose()
call null(vrms, n1)
do i=1,n1
	if ( i*d1 > twater )
	vrms(i)=vwater + alpha * (i*d1 - twater)**beta
	else
	vrms(i)=vwater
#call slice('vrms.h',4,n1,1,vrms)
call srite( 'out',  vrms, n1*4)

return; end
