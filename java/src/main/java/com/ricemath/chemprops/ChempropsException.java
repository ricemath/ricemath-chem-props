package com.ricemath.chemprops;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/**
 * Error of the C library. The error kind is an enum; the other fields are the fields of the C
 * error detail. A numeric status code is never given to the caller.
 */
public final class ChempropsException extends RuntimeException {
  /** Serial version. */
  private static final long serialVersionUID = 1L;

  /** The kind of an error. */
  public enum Kind {
    /** An input is not valid. */
    INVALID_INPUT,
    /** The inputs are valid but the result does not exist. */
    NO_VALUE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library caught an internal panic. */
    PANIC,
    /** The library gave an error that this binding does not know. */
    UNKNOWN_ERROR
  }

  /** The error kind. */
  private final Kind kind;
  /** The position of the failing parameter, or -1. */
  private final int position;
  /** The name of the failing field. */
  private final String field;
  /** The reason text. */
  private final String reason;
  /** The presence bits of the numeric detail fields. */
  private final int set;
  /** The expected integer. */
  private final long expected;
  /** The found integer. */
  private final long found;
  /** The index. */
  private final long index;
  /** The expected real value. */
  private final double expectedValue;
  /** The found real value. */
  private final double foundValue;

  ChempropsException(
      Kind kind,
      int position,
      String field,
      String reason,
      int set,
      long expected,
      long found,
      long index,
      double expectedValue,
      double foundValue) {
    super(describe(kind, position, field, reason));
    this.kind = kind;
    this.position = position;
    this.field = field;
    this.reason = reason;
    this.set = set;
    this.expected = expected;
    this.found = found;
    this.index = index;
    this.expectedValue = expectedValue;
    this.foundValue = foundValue;
  }

  private static String describe(Kind kind, int position, String field, String reason) {
    StringBuilder text = new StringBuilder(kind.name());
    if (!field.isEmpty()) {
      text.append(": field ").append(field);
    }
    if (position >= 0) {
      text.append(" (parameter ").append(position).append(')');
    }
    if (!reason.isEmpty()) {
      text.append(": ").append(reason);
    }
    return text.toString();
  }

  /**
   * Returns the error kind.
   *
   * @return the kind
   */
  public Kind kind() {
    return kind;
  }

  /**
   * Returns the position of the failing parameter, counted from 0.
   *
   * @return the position, or -1 when the error is not about one parameter
   */
  public int position() {
    return position;
  }

  /**
   * Returns the name of the failing field.
   *
   * @return the name, or an empty text
   */
  public String field() {
    return field;
  }

  /**
   * Returns the reason text of the C library.
   *
   * @return the reason, or an empty text
   */
  public String reason() {
    return reason;
  }

  /**
   * Returns the expected integer of the detail.
   *
   * @return the value, or empty when the library did not set it
   */
  public OptionalLong expected() {
    return (set & 1) != 0 ? OptionalLong.of(expected) : OptionalLong.empty();
  }

  /**
   * Returns the found integer of the detail.
   *
   * @return the value, or empty when the library did not set it
   */
  public OptionalLong found() {
    return (set & 2) != 0 ? OptionalLong.of(found) : OptionalLong.empty();
  }

  /**
   * Returns the index of the detail.
   *
   * @return the value, or empty when the library did not set it
   */
  public OptionalLong index() {
    return (set & 4) != 0 ? OptionalLong.of(index) : OptionalLong.empty();
  }

  /**
   * Returns the expected real value of the detail.
   *
   * @return the value, or empty when the library did not set it
   */
  public OptionalDouble expectedValue() {
    return (set & 8) != 0 ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
  }

  /**
   * Returns the found real value of the detail.
   *
   * @return the value, or empty when the library did not set it
   */
  public OptionalDouble foundValue() {
    return (set & 16) != 0 ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
  }
}
