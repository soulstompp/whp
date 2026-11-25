<?php
class AppException extends DomainException { }
throw new AppException("custom message", 77); // refused here
