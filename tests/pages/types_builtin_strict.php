<?php declare(strict_types=1);
// built-ins under strict types
echo "24: "; try { var_dump(strlen(5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "25: "; try { var_dump(strlen(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "26: "; try { var_dump(str_repeat("a", "3")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "27: "; try { var_dump(str_repeat("a", 2.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "28: "; try { var_dump(sqrt(4)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "29: "; try { var_dump(abs("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "30: "; try { var_dump(round(5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "31: "; try { var_dump(intdiv(5.0, 2)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "32: "; try { var_dump(substr("abc", 1, null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "44: "; try { var_dump(printf("%d\n", "5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "45: "; try { var_dump(5 + "5"); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "46: "; try { var_dump("a" . 5); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "47: "; try { var_dump((int) "5abc"); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "48: "; $v = 5; $v .= 1; var_dump($v);
echo "50: "; try { var_dump(is_int("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
