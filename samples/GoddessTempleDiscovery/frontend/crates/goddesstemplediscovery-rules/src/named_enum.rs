//! The one macro the crate uses: a plain enum with the desktop game's value names.

/// Declares an enum whose values carry the desktop game's names: `ALL` lists the values in
/// declaration order (the order of the C# `Enum.GetValues`), `name` gives a value's name as the
/// desktop game spells it (it appears in the state hash, the journal and the fixtures), `index`
/// gives its position (the C# enum's integer value), and `Display` writes the name.
macro_rules! named_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$vmeta:meta])*
                $variant:ident,
            )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis enum $name {
            $(
                $(#[$vmeta])*
                $variant,
            )+
        }

        impl $name {
            /// Every value, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];

            /// The value's name, as the desktop game spells it.
            pub fn name(self) -> &'static str {
                match self {
                    $($name::$variant => stringify!($variant),)+
                }
            }

            /// The value's position in declaration order, from 0.
            pub fn index(self) -> usize {
                self as usize
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}
