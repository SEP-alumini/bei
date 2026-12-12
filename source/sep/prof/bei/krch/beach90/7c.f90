program Goodie
  !
  !% Fig 1.1-7c
  use sep

  implicit none
  integer,      parameter :: nt=300, nx=64, nb=50, nz=12
  real,         parameter :: tras=  .02,	xras=.12, v=1.
  integer                 :: it, ix, iz, ib, it0, iz0, ix0
  real                    :: t,z,sqrt,x,x0,arg,theta, r
  real, dimension (nb)    :: b 
  real, dimension (nt,nx) :: data

  call sep_init ()
  call to_history ("n1",nt)
  call to_history ("n2",nx)
  call to_history ("esize",4)
  call to_history ("d1",tras)
  call to_history ("d2",xras)
  call sep_close()

  b = (/ (exp(-3.*ib/20.) * sin ( ib*6.28 /20. ), ib =1, nb) /)
  data = 0.

  do iz = 1, nz 
     iz0 = (iz*nt)/nz
     x0 =  iz0 * tan( 6.283*45./360.)
     do ix = 1,nx 
        x = ix * xras/tras
        it0 = sqrt( iz0*iz0 + (x-x0)**2 )
        do ib=1,nb 
           it = it0+ib-1
           if(it <= nt) data(it,ix) = data(it,ix) + b(ib)
        end do
     end do
  end do

  call sep_write (data)
  call exit(0)
end program Goodie
