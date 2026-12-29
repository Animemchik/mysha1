macro_rules! define_round_body {
    ($name:ident, $round:literal, $f:expr, $k:expr, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        pub(crate) fn $name(w: &mut [u32; 16], state: &mut [u32; 5]) {
            let [$a, $b, $c, $d, $e] = *state;
            let slot = $round & 15;

            if $round >= 16 {
                w[slot] =
                    (w[($round + 13) & 15] ^ w[($round + 8) & 15] ^ w[($round + 2) & 15] ^ w[slot])
                        .rotate_left(1);
            }

            let temp = $a
                .rotate_left(5)
                .wrapping_add($f)
                .wrapping_add($e)
                .wrapping_add($k)
                .wrapping_add(w[slot]);

            *state = [temp, $a, $b.rotate_left(30), $c, $d];
        }
    };
}

macro_rules! define_round {
    ($name:ident, $round:literal, f0, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident) => {
        define_round_body!(
            $name,
            $round,
            crate::macroses::f0!($b, $c, $d),
            crate::constants::K[0],
            $a,
            $b,
            $c,
            $d,
            $e
        );
    };
    ($name:ident, $round:literal, f1, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident) => {
        define_round_body!(
            $name,
            $round,
            crate::macroses::f1!($b, $c, $d),
            crate::constants::K[1],
            $a,
            $b,
            $c,
            $d,
            $e
        );
    };
    ($name:ident, $round:literal, f2, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident) => {
        define_round_body!(
            $name,
            $round,
            crate::macroses::f2!($b, $c, $d),
            crate::constants::K[2],
            $a,
            $b,
            $c,
            $d,
            $e
        );
    };
    ($name:ident, $round:literal, f3, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident) => {
        define_round_body!(
            $name,
            $round,
            crate::macroses::f3!($b, $c, $d),
            crate::constants::K[3],
            $a,
            $b,
            $c,
            $d,
            $e
        );
    };
}

macro_rules! define_rounds {
    ($( $name:ident: $round:literal: $function:ident ),+ $(,)?) => {
        $(define_round!($name, $round, $function, a, b, c, d, e);)+

        pub(crate) fn run(w: &mut [u32; 16], state: &mut [u32; 5]) {
            $($name(w, state);)+
        }
    };
}

define_rounds!(
    sha1_round_00: 0: f0,
    sha1_round_01: 1: f0,
    sha1_round_02: 2: f0,
    sha1_round_03: 3: f0,
    sha1_round_04: 4: f0,
    sha1_round_05: 5: f0,
    sha1_round_06: 6: f0,
    sha1_round_07: 7: f0,
    sha1_round_08: 8: f0,
    sha1_round_09: 9: f0,
    sha1_round_10: 10: f0,
    sha1_round_11: 11: f0,
    sha1_round_12: 12: f0,
    sha1_round_13: 13: f0,
    sha1_round_14: 14: f0,
    sha1_round_15: 15: f0,
    sha1_round_16: 16: f0,
    sha1_round_17: 17: f0,
    sha1_round_18: 18: f0,
    sha1_round_19: 19: f0,
    sha1_round_20: 20: f1,
    sha1_round_21: 21: f1,
    sha1_round_22: 22: f1,
    sha1_round_23: 23: f1,
    sha1_round_24: 24: f1,
    sha1_round_25: 25: f1,
    sha1_round_26: 26: f1,
    sha1_round_27: 27: f1,
    sha1_round_28: 28: f1,
    sha1_round_29: 29: f1,
    sha1_round_30: 30: f1,
    sha1_round_31: 31: f1,
    sha1_round_32: 32: f1,
    sha1_round_33: 33: f1,
    sha1_round_34: 34: f1,
    sha1_round_35: 35: f1,
    sha1_round_36: 36: f1,
    sha1_round_37: 37: f1,
    sha1_round_38: 38: f1,
    sha1_round_39: 39: f1,
    sha1_round_40: 40: f2,
    sha1_round_41: 41: f2,
    sha1_round_42: 42: f2,
    sha1_round_43: 43: f2,
    sha1_round_44: 44: f2,
    sha1_round_45: 45: f2,
    sha1_round_46: 46: f2,
    sha1_round_47: 47: f2,
    sha1_round_48: 48: f2,
    sha1_round_49: 49: f2,
    sha1_round_50: 50: f2,
    sha1_round_51: 51: f2,
    sha1_round_52: 52: f2,
    sha1_round_53: 53: f2,
    sha1_round_54: 54: f2,
    sha1_round_55: 55: f2,
    sha1_round_56: 56: f2,
    sha1_round_57: 57: f2,
    sha1_round_58: 58: f2,
    sha1_round_59: 59: f2,
    sha1_round_60: 60: f3,
    sha1_round_61: 61: f3,
    sha1_round_62: 62: f3,
    sha1_round_63: 63: f3,
    sha1_round_64: 64: f3,
    sha1_round_65: 65: f3,
    sha1_round_66: 66: f3,
    sha1_round_67: 67: f3,
    sha1_round_68: 68: f3,
    sha1_round_69: 69: f3,
    sha1_round_70: 70: f3,
    sha1_round_71: 71: f3,
    sha1_round_72: 72: f3,
    sha1_round_73: 73: f3,
    sha1_round_74: 74: f3,
    sha1_round_75: 75: f3,
    sha1_round_76: 76: f3,
    sha1_round_77: 77: f3,
    sha1_round_78: 78: f3,
    sha1_round_79: 79: f3,
);
