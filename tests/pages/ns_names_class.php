<?php
namespace { class C { function w() { return static::class; } } }
namespace A { class C extends \C {} interface I {} trait T { function t() { return __TRAIT__ . "|" . __CLASS__ . "|" . self::class; } } }
namespace A\B { class C extends \C {} }
namespace A { echo "1: ", (new C)->w(), "\n"; }
namespace A { echo "2: ", (new B\C)->w(), " ", (new \C)->w(), " ", (new namespace\C)->w(), "\n"; }
namespace A { echo "3: ", C::class, " ", B\C::class, " ", \C::class, " ", namespace\C::class, "\n"; }
namespace A { echo "4: ", Nope::class, " ", \X\Y::class, " (::class needs no class)\n"; }
namespace A { echo "5: ", c::class, " ", (new c)->w(), " (::class keeps the spelling; get_class the declared one)\n"; }
namespace A { echo "6: ", (new C) instanceof C ? "y" : "n", (new C) instanceof \C ? "y" : "n", (new C) instanceof Nope ? "y" : "n", "\n"; }
namespace A { class D implements I { use T; } echo "7: ", (new D)->t(), "\n"; }
namespace A { echo "8: ", implode(",", class_implements(new D)), " ", implode(",", class_uses(new D)), " ", get_parent_class(new C), "\n"; }
namespace A { $n = 'A\C'; echo "9: ", (new $n)->w(), "\n"; }
namespace A { $n = '\A\C'; echo "10: ", (new $n)->w(), " ", get_class(new $n), "\n"; }
namespace A { $n = 'C'; echo "11: ", (new $n)->w(), " (a string class name is fully qualified)\n"; }
namespace A { echo "12: ", class_exists('A\C') ? 'y' : 'n', class_exists('\A\C') ? 'y' : 'n', class_exists('a\c') ? 'y' : 'n', class_exists('C') ? 'y' : 'n', class_exists('A\Nope') ? 'y' : 'n', "\n"; }
namespace A { echo "13: ", interface_exists('A\I') ? 'y' : 'n', trait_exists('A\T') ? 'y' : 'n', "\n"; }
namespace A { try { throw new \Exception("e"); } catch (\Exception $e) { echo "14: ", get_class($e), "\n"; } }
namespace A { echo "15: "; try { try { throw new \Exception("x"); } catch (Exception $e) { echo "caught by A\\Exception?"; } } catch (\Exception $e) { echo "not caught by catch(Exception): ", get_class($e); } echo "\n"; }
namespace A { echo "16: ", \strlen(Exception::class), " ", Exception::class, "\n"; }
namespace A { class S { static function make() { return new static; } function names() { return self::class . "|" . static::class . "|" . get_class($this); } } echo "20: ", (new S)->names(), "\n"; }
namespace A { echo "21: ", get_class(S::make()), " ", S::class, "\n"; }
namespace A { echo "26: ", is_a(new C, 'A\C') ? 'y' : 'n', is_a(new C, '\A\C') ? 'y' : 'n', is_subclass_of(new C, 'C') ? 'y' : 'n', "\n"; }
