# Half-order derivative.
#
# < in.H Halfdif conj=0  > out.H
#
#	conj=0 is causal.
#	conj=1 is anticausal.
#%
integer conj,n1,n2
from history:	integer n1, n2
allocate:	real data(n1), model(n1)

subroutine doit( n1,n2, data, model)
integer n1, i2, n2, conj
real data(n1), model(n1)
from par:	integer conj=0
call hclose()
do i2= 1, n2 {
	if( conj == 0)
		call sreed( 'in', model, n1*4)
	else
		call sreed( 'in',  data, n1*4)
	call halfdifa( conj, 0, n1, model, data)
	if( conj == 0)
		call srite( 'out',  data, n1*4)
	else
		call srite( 'out', model, n1*4)
	}
return; end
