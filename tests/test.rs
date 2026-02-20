#![cfg(test)]

macro_rules! assert_impls {
    ($name:ident [$($input:tt)*] => $($($segment:ident)::*),*) => {
        mod $name {
            #[derive_aliases::derive($($input)*)]
            pub struct A(());
        }

        // HACK: since we can't use `+` as repetition separator
        #[allow(warnings, reason = "only for type check")]
        fn $name<A: $($($segment)::* +)* Sized>() {
            $name::<$name::A>();
        }
    };
}

pub use ::core::clone::Clone as CrateClone;
pub use ::core::cmp::{Eq as CrateEq, PartialEq as CratePartialEq};
pub mod nested_traits {
    pub use ::core::cmp::PartialEq as CrateNestedPartialEq;
}

pub mod derive_alias {
    mod foo {
        derive_aliases::define! {
            #![export_derive_aliases]

            Eq = ::core::cmp::Eq, ::core::cmp::PartialEq;
            AndMore = ::std::hash::Hash, ..Ord, ::core::clone::Clone, ::core::marker::Copy, ::core::default::Default;
        }
    }
    mod bar {
        derive_aliases::define! {
            Ord = ::core::cmp::PartialOrd, ::core::cmp::Ord, ..Eq;
            // ..Ord and ..Eq are tested together on purpose.
            // Their expansions intersect, but `Eq` is an external alias and we want to detect that it works correctly
            Everything = ::std::hash::Hash, ..Ord, ..Eq, ::core::marker::Copy, ::core::clone::Clone, ::core::default::Default;
        }
    }
    mod crate_paths_local {
        derive_aliases::define! {
            LocalEq = crate::CratePartialEq, crate::CrateEq;
            MixedEq = crate::CratePartialEq, ::core::cmp::Eq;
            NestedEq = crate::nested_traits::CrateNestedPartialEq, crate::CrateEq;
        }
    }
    mod crate_paths_extern_base {
        derive_aliases::define! {
            EqSet = crate::CratePartialEq, crate::CrateEq;
        }
    }
    mod crate_paths_extern_extra {
        derive_aliases::define! {
            EqSetTwice = ..EqSet, ..EqSet;
        }
    }

    pub(crate) use bar::{Everything, Ord};
    pub(crate) use crate_paths_extern_base::EqSet;
    pub(crate) use crate_paths_extern_extra::EqSetTwice;
    pub(crate) use crate_paths_local::{LocalEq, MixedEq, NestedEq};
    pub use foo::*;
}

assert_impls!(a [Clone] => Clone);
assert_impls!(b [..Eq] => Eq, PartialEq);
assert_impls!(c [..AndMore] => PartialOrd, Ord, PartialEq, Eq, Copy, Clone, Default, std::hash::Hash);
assert_impls!(d [..Ord] => PartialOrd, Ord, PartialEq, Eq);
assert_impls!(e [..Everything] => std::hash::Hash, PartialOrd, Ord, Eq, PartialEq, Copy, Clone, Default);

assert_impls!(f [..Eq, Clone] => Eq, PartialEq, Clone);
assert_impls!(g [Clone, ..Eq] => Eq, PartialEq, Clone);

assert_impls!(h [Clone, ..Eq, Copy] => Eq, PartialEq, Clone, Copy);
assert_impls!(i [..Eq, Clone, Copy] => Eq, PartialEq, Clone, Copy);
assert_impls!(j [Clone, Copy, ..Eq] => Eq, PartialEq, Clone, Copy);

assert_impls!(m [..Eq, ..Eq] => Eq, PartialEq);
assert_impls!(n [crate::CrateClone, ..LocalEq] => Eq, PartialEq, Clone);
assert_impls!(o [..LocalEq, crate::CrateClone] => Eq, PartialEq, Clone);
assert_impls!(p [crate::CrateClone] => Clone);
assert_impls!(q [..EqSetTwice] => Eq, PartialEq);
assert_impls!(r [..MixedEq, crate::CrateClone] => Eq, PartialEq, Clone);
assert_impls!(s [..NestedEq, crate::CrateClone] => Eq, PartialEq, Clone);

#[test]
fn ui() {
    let harness = trybuild::TestCases::new();
    harness.compile_fail("tests/ui/*.rs");
}
