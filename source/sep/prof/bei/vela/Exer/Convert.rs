# convert  <in.H >out.H 
#
#Requred:  
#
#   
#Optional:  
#
#-------------------------------------------
#Author: Robert Clapp, ESMB 463, 7230253
#
#Date Created:Fri Apr 26 13:10:43 1996
#
#
#Purpose: 
# 
#%end of self-documentation 
#
integer n1,esize 
from either: integer n1,n2,esize:esize=4 
 
allocate: real in(n1,n2) ,out(2 , n2)
subroutine convert(n1,in,n2,esize,out) 
integer n1,esize,n2 
real in(n1,n2),out(2,n2)
integer i1

call sreed("in",in,4*n1*n2)

do i1=1,n2{
	out(1,i1)=in(1,i1)
	out(2,i1)=in(2,i1)
}
call srite("out",out,2*n2*4)

to history: integer esize:8,n2:1,n1:n2
return;end
