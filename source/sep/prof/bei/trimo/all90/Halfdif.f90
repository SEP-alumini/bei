! Half-order derivative.
!
! < in.H Halfdif adj=0  > out.H
!
!	adj=0 is causal.
!	adj=1 is anticausal.
program Halfdiff
  use sep
  use halfdif

  implicit none
  integer :: n1, n2, stat, i2
  logical :: adj
  real, dimension (:), allocatable :: data, modl

  call sep_init ()
  call from_history (n1, n2)
  call from_par ("adj",adj,.false.)
  call sep_close ()
  call halfdif_init (n1)

  allocate (data(n1),modl(n1))

  do i2= 1, n2 
     call sep_read (modl)

!     data = modl
     if (adj) then
        stat =  halfdif_lop (.true., .false., data, modl)
     else
        stat =  halfdif_lop (.false., .false., modl, data)
     end if

     ! write(0,*)'I am here'

     call sep_write (data)
  end do

  deallocate (data,modl)

end program Halfdiff


