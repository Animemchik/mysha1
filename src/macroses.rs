macro_rules! f0 {
    ($b:expr, $c:expr, $d:expr) => {
        ($b & $c) | ((!$b) & $d)
    };
}
macro_rules! f1 {
    ($b:expr, $c:expr, $d:expr) => {
        $b ^ $c ^ $d
    };
}
macro_rules! f2 {
    ($b:expr, $c:expr, $d:expr) => {
        ($b & $c) | ($d & ($b | $c))
    };
}
macro_rules! f3 {
    ($b:expr, $c:expr, $d:expr) => {
        $b ^ $c ^ $d
    };
}

pub(crate) use f0;
pub(crate) use f1;
pub(crate) use f2;
pub(crate) use f3;

#[cfg(not(feature = "inspect"))]
macro_rules! round {
    ($i:literal, $f:expr, $k:expr, $w:ident, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident, $slot:ident, $temp:ident) => {{
        $slot = $i & 15;
        if $i >= 16 {
            $w[$slot] = ($w[($i + 13) & 15] ^ $w[($i + 8) & 15] ^ $w[($i + 2) & 15] ^ $w[$slot])
                .rotate_left(1);
        }

        $temp = $a
            .rotate_left(5)
            .wrapping_add($f)
            .wrapping_add($e)
            .wrapping_add($k)
            .wrapping_add($w[$slot]);

        $e = $d;
        $d = $c;
        $c = $b.rotate_left(30);
        $b = $a;
        $a = $temp;
    }};
}

#[cfg(not(feature = "inspect"))]
pub(crate) use round;

#[cfg(not(feature = "inspect"))]
macro_rules! rounds {
    (f0, $w:ident, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident, $slot:ident, $temp:ident; $($i:literal),+ $(,)?) => {
        $(crate::macroses::round!(
            $i,
            crate::macroses::f0!($b, $c, $d),
            crate::constants::K[0],
            $w, $a, $b, $c, $d, $e, $slot, $temp
        );)+
    };
    (f1, $w:ident, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident, $slot:ident, $temp:ident; $($i:literal),+ $(,)?) => {
        $(crate::macroses::round!(
            $i,
            crate::macroses::f1!($b, $c, $d),
            crate::constants::K[1],
            $w, $a, $b, $c, $d, $e, $slot, $temp
        );)+
    };
    (f2, $w:ident, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident, $slot:ident, $temp:ident; $($i:literal),+ $(,)?) => {
        $(crate::macroses::round!(
            $i,
            crate::macroses::f2!($b, $c, $d),
            crate::constants::K[2],
            $w, $a, $b, $c, $d, $e, $slot, $temp
        );)+
    };
    (f3, $w:ident, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident, $slot:ident, $temp:ident; $($i:literal),+ $(,)?) => {
        $(crate::macroses::round!(
            $i,
            crate::macroses::f3!($b, $c, $d),
            crate::constants::K[3],
            $w, $a, $b, $c, $d, $e, $slot, $temp
        );)+
    };
}

#[cfg(not(feature = "inspect"))]
pub(crate) use rounds;
