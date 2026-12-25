# Running statistics for values that arrive one at a time.
# Each constructor returns an object with the same method names as the C library. The object
# owns a state of 64 bytes. Every constructor takes single = TRUE for single precision.

.stream_call <- function(prefix, single, state, method, other = raw(), a = double(), b = double()) {
  name <- paste0(prefix, "_", method, if (single) "_f32" else "")
  out <- .Call(rm_stream, name, state, other, .numbers(a, "x"), .numbers(b, "y"))
  if (out[[3L]] != 0L) {
    kind <- .kinds[min(out[[3L]], length(.kinds))]
    field <- out[[4L]]
    text <- paste0("rm_", name, ": ", kind, if (nzchar(field)) paste0(" (", field, ")"),
                   ": ", out[[5L]])
    stop(structure(
      class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
      list(message = text, call = NULL, kind = kind, field = field, reason = out[[5L]])
    ))
  }
  out
}

# Build the object: `methods` maps a method name to its kind (see below).
.stream_object <- function(prefix, class_name, methods, single, ...) {
  single <- .flag(single) == 1L
  state <- .stream_call(prefix, single, raw(64L), "init", a = as.double(c(...)))[[1L]]
  self <- new.env(parent = emptyenv())
  step <- function(method, other = raw(), a = double(), b = double()) {
    out <- .stream_call(prefix, single, state, method, other, a, b)
    state <<- out[[1L]]
    out[[2L]]
  }
  for (method in names(methods)) {
    local({
      m <- method
      kind <- methods[[m]]
      self[[m]] <- switch(kind,
        one = function(x) { step(m, a = x); invisible(self) },
        two = function(x, y) { step(m, a = c(x, y)); invisible(self) },
        array = function(x) { step(m, a = x); invisible(self) },
        arrays = function(x, y) { step(m, a = x, b = y); invisible(self) },
        merge = function(other) { step(m, other = other$state()); invisible(self) },
        bias = function(unbiased = TRUE) step(m, a = .flag(unbiased)),
        get = function() step(m)
      )
    })
  }
  self$state <- function() state
  class(self) <- c(class_name, "ricemath_stream")
  self
}

rm_running_moments <- function(single = FALSE) {
  .stream_object("running_moments", "rm_running_moments",
    c(push = "one", push_array = "array", merge = "merge", count = "get", mean = "get",
      variance = "get", variance_population = "get", standard_deviation = "get",
      standard_error = "get", min = "get", max = "get", skewness = "bias", kurtosis = "bias"),
    single)
}

rm_running_weighted <- function(single = FALSE) {
  .stream_object("running_weighted", "rm_running_weighted",
    c(push = "two", push_array = "arrays", merge = "merge", count = "get",
      sum_of_weights = "get", mean = "get", variance = "get"),
    single)
}

rm_running_covariance <- function(single = FALSE) {
  .stream_object("running_covariance", "rm_running_covariance",
    c(push = "two", push_array = "arrays", merge = "merge", count = "get", covariance = "get",
      correlation = "get", slope = "get", intercept = "get"),
    single)
}

rm_exponential_moments <- function(alpha, single = FALSE) {
  .stream_object("exponential_moments", "rm_exponential_moments",
    c(push = "one", push_array = "array", count = "get", mean = "get", variance = "get",
      standard_deviation = "get"),
    single, .one(alpha, "alpha"))
}

# Running histogram and quantile sketch. The state lives in C memory (it keeps pointers to its
# buffers); one call takes a whole vector. `push_array_skipping` returns the number of values
# that were not finite.
.quant_call <- function(op, single, handle = NULL, other = NULL, a = double(), b = 0) {
  out <- .Call(rm_quant, op, handle, other, as.double(a), as.double(b), as.integer(single))
  if (out[[2L]] != 0L) {
    kind <- .kinds[min(out[[2L]], length(.kinds))]
    field <- out[[3L]]
    text <- paste0("rm_running_", op, ": ", kind, if (nzchar(field)) paste0(" (", field, ")"),
                   ": ", out[[4L]])
    stop(structure(
      class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
      list(message = text, call = NULL, kind = kind, field = field, reason = out[[4L]])
    ))
  }
  out[[1L]]
}

.quant_object <- function(class_name, handle, single, extra) {
  self <- new.env(parent = emptyenv())
  self$push_array <- function(x) {
    .quant_call("push", single, handle, a = .numbers(x, "x"))
    invisible(self)
  }
  self$push_array_skipping <- function(x) {
    .quant_call("skip", single, handle, a = .numbers(x, "x"))
  }
  self$merge <- function(other) {
    .quant_call("merge", single, handle, other = other$handle())
    invisible(self)
  }
  self$handle <- function() handle
  for (name in names(extra)) self[[name]] <- extra[[name]]
  class(self) <- c(class_name, "ricemath_stream")
  self
}

rm_running_histogram <- function(edges, single = FALSE) {
  single <- .flag(single) == 1L
  handle <- .quant_call("new_hist", single, a = .numbers(edges, "edges"))
  .quant_object("rm_running_histogram", handle, single, list(
    quantile_bins = function(q) {
      out <- .quant_call("quantile", single, handle, a = .one(q, "q"))
      c(lower = out[[1L]], upper = out[[2L]])
    },
    counts = function() .quant_call("counts", single, handle)
  ))
}

rm_quantile_sketch <- function(relative_error, min_abs, length = 2048, single = FALSE) {
  single <- .flag(single) == 1L
  handle <- .quant_call("new_sketch", single,
                        a = c(.one(relative_error, "relative_error"), .one(min_abs, "min_abs")),
                        b = .one(length, "length"))
  .quant_object("rm_quantile_sketch", handle, single, list(
    quantile = function(q) {
      out <- .quant_call("quantile", single, handle, a = .one(q, "q"))
      list(value = out[[1L]], bound_holds = out[[2L]] == 1)
    }
  ))
}
