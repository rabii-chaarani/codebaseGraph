// An external definition in a different program unit does not override
// an implicit intrinsic. Reserve generic and specific intrinsic names
// until a supported caller-side declaration proves another binding.
const NAMES: &str = "
abs achar acos acosd acospi acosh adjustl adjustr aimag aint all allocated anint any
asin asind asinpi asinh associated atan atand atanpi atan2 atan2d atan2pi atanh
atomic_add atomic_and atomic_cas atomic_define atomic_fetch_add atomic_fetch_and
atomic_fetch_or atomic_fetch_xor atomic_or atomic_ref atomic_xor
bessel_j0 bessel_j1 bessel_jn bessel_y0 bessel_y1 bessel_yn bge bgt bit_size ble blt btest
ceiling char cmplx co_broadcast co_max co_min co_reduce co_sum command_argument_count
compiler_options compiler_version conjg cos cosd cospi cosh count cpu_time cshift
date_and_time dble digits dim dot_product dprod dshiftl dshiftr
eoshift epsilon erf erfc erfc_scaled event_query execute_command_line exp exponent extends_type_of
failed_images findloc floor fraction gamma get_command get_command_argument
get_environment_variable get_team huge hypot iachar iall iand iany ibclr ibits ibset
ichar ieor image_index image_status index int ior iparity is_contiguous is_iostat_end
is_iostat_eor ishft ishftc kind lbound lcobound leadz len len_trim lge lgt lle llt
log log10 log_gamma logical maskl maskr matmul max maxexponent maxloc maxval
merge merge_bits min minexponent minloc minval mod modulo move_alloc mvbits
nearest new_line nint norm2 not null num_images out_of_range pack parity popcnt
poppar precision present product radix random_init random_number random_seed
range rank real reduce repeat reshape rrspacing same_type_as scale scan
selected_char_kind selected_int_kind selected_logical_kind selected_real_kind
set_exponent shape shifta shiftl shiftr sign sin sind sinpi sinh size spacing
spread sqrt stopped_images storage_size sum system_clock tan tand tanpi tanh
team_number this_image tiny trailz transfer transpose trim ubound ucobound unpack
verify c_associated c_f_pointer c_f_procpointer c_funloc c_loc c_sizeof
alog alog10 amax0 amax1 amin0 amin1 amod cabs ccos cexp clog csin csqrt
dabs dacos dasin datan datan2 dcos dcosh ddim dexp dint dlog dlog10
dmax1 dmin1 dmod dnint dsign dsin dsinh dsqrt dtan dtanh float iabs idim
idint idnint ifix isign max0 max1 min0 min1 sngl cotan cotand cotanpi
";
pub(super) fn intrinsic(name: &str) -> bool {
    NAMES
        .split_ascii_whitespace()
        .any(|n| n.eq_ignore_ascii_case(name))
}
