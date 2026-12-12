program Halfd
  ! Half-order derivative.
  !
  ! < in.H Halfdif conj=0  > out.H
  !
  !	conj=0 is causal.
  !	conj=1 is anticausal.
  !%
  use sep
  use halfdif

  implicit none
  integer                          :: conj,n1,n2,i2, stat
  logical                          :: adj
  real, dimension (:), allocatable :: data, model

  call sep_init ()
  call from_history (n1, n2)
  call from_par ("conj",conj,0) ; adj = (conj == 1)
  call sep_close ()
  call halfdif_init(n1)

  allocate (data(n1), model(n1))

  do i2= 1, n2 
     if (adj) then
        call sep_read (data)
     else
        call sep_read (model)
     end if

     stat = halfdif_lop (adj, .false., model, data)

     if (adj) then
        call sep_write (model)
     else
        call sep_write (data)
     end if
  end do

  deallocate (data, model)
  call exit (0)
end program Halfd
