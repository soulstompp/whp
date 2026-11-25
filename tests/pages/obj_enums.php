<?php
enum Suit { case Hearts; case Spades; function color() { return match($this) { Suit::Hearts => 'Red', Suit::Spades => 'Black' }; } const Wild = self::Spades; static function fav() { return self::Hearts; } }
enum Num: int { case One = 1; case Two = 2; case Ten = 10; }
enum Str: string { case A = 'a'; case B = 'b'; }
// (a declaration only obj_enums_later.php needs)
// (a declaration only obj_enums_later.php needs)
echo "1: "; echo Suit::Hearts->name, Suit::Hearts->color(), "\n";
echo "2: "; var_dump(Suit::Hearts);
echo "3: "; var_dump(Suit::Hearts === Suit::Hearts, Suit::Hearts == Suit::Spades, Suit::Hearts instanceof Suit, Suit::Hearts instanceof UnitEnum, Num::One instanceof BackedEnum, Suit::Hearts instanceof BackedEnum);
echo "4: "; echo count(Suit::cases()), Suit::cases()[1]->name, "\n";
echo "5: "; var_dump(Num::cases());
echo "6: "; echo Num::from(2)->name, Num::tryFrom(3) === null ? "null" : "x", Num::from("10")->name, "\n";
echo "7: "; try { Num::from(3); } catch (ValueError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { Str::from('z'); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
echo "9: "; echo Str::B->value, Num::Ten->value, "\n";
echo "10: "; var_dump(Str::A);
echo "11: "; print_r(Suit::Hearts); echo "|"; print_r(Num::One); echo "\n";
echo "12: "; var_export(Num::One); echo "|"; var_export(Suit::Spades); echo "\n";
echo "13: "; echo Suit::Wild->name, Suit::fav()->name, "\n";
// 14: in obj_enums_later.php
echo "15: "; var_dump(Suit::Hearts == 'Hearts', Num::One == 1, Num::One == Num::One);
echo "16: "; $c = Suit::Hearts; echo match($c) { Suit::Hearts => "h", default => "o" }, "\n";
echo "17: "; echo gettype(Suit::Hearts), get_class(Suit::Spades), "\n";
echo "18: "; $a = [Suit::Hearts, Suit::Spades]; echo in_array(Suit::Spades, $a, true) ? "y" : "n", array_search(Suit::Spades, $a), "\n";
echo "19: "; try { new Suit; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "20: "; try { clone Suit::Hearts; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "21: "; $s = Suit::Hearts; try { $s->x = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "22: "; echo constant('Suit::Spades')->name, "\n";
echo "23: "; var_dump((array) Num::Two);
echo "24: "; var_dump(Suit::Hearts < Suit::Spades, Suit::Hearts > Suit::Spades, Num::One < Num::Two);
echo "25: "; echo enum_exists('Suit') ? "y" : "n", class_exists('Suit') ? "y" : "n", "\n";
// 26: in obj_enums_later.php
echo "27: "; var_dump(Num::tryFrom(0), Str::tryFrom('a'));
echo "28: "; echo implode(",", class_implements(Num::One)), "|", implode(",", class_implements(Suit::Hearts)), "\n";
echo "29: "; var_dump(Num::One->value + 1);
echo "30: "; $x = Suit::Hearts; $y = Suit::Hearts; var_dump(spl_object_id($x) === spl_object_id($y));
echo "31: "; try { $s->name = 'X'; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "32: "; var_dump(isset(Suit::Hearts->name), isset(Suit::Hearts->value), isset(Num::One->value));
// 33: in obj_enums_later.php
// 34: in obj_enums_later.php
// 35: in obj_enums_later.php
// 36: in obj_enums_later.php
// 37: in obj_enums_later.php
echo "38: "; var_dump(Suit::Hearts == true, (bool) Suit::Hearts);
echo "39: "; enum Empt {} var_dump(Empt::cases());
echo "40: "; echo Num::from(1.0)->name, "\n";
