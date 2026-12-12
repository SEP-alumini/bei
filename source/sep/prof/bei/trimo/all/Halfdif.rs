# Half-order derivative.
#
# < in.H Halfdif adj=0  > out.H
#
#	adj=0 is causal.
#	adj=1 is anticausal.
#%
integer adj,n1,n2
from history:	integer n1, n2
allocate:	real data(n1), model(n1)

subroutine doit( n1,n2, data, model)
integer n1, i2, n2, adj
real data(n1), model(n1)
from par:	integer adj=0
call hclose()
do i2= 1, n2 {
	if( adj == 0)
		call sreed( 'in', model, n1*4)
	else
		call sreed( 'in',  data, n1*4)
	call halfdifa(adj,0, n1, model, data)
	if( adj == 0)
		call srite( 'out',  data, n1*4)
	else
		call srite( 'out', model, n1*4)
	}
return; end
