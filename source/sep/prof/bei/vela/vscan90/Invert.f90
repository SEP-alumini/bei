program Invert
  ! <in.H  Invert  > out.H
  !
  !	out = 1./in
  !%
  use sep

  implicit none
  integer                            :: n1, n2, n3
  real, dimension (:,:), allocatable :: data

  call sep_init ()
  call from_history (n1, n2)
  call to_history ("title"," ")
  call sep_close ()

  allocate (data (n1,n2))
  call sep_read (data)
  call sep_write (1./data) 
  deallocate (data)
  call exit (0)
end program Invert
