\name{corrected_fin_length}
\alias{corrected_fin_length}
\alias{corrected_fin_length_f32}
\title{corrected_fin_length}
\description{
Adds an equivalent length to account approximately for heat lost from a fin tip.
}
\usage{
corrected_fin_length(length, area_over_perimeter)
corrected_fin_length_f32(length, area_over_perimeter)
}
\arguments{
\item{length}{Input of corrected_fin_length. See the README for its unit and limits.}
\item{area_over_perimeter}{Input of corrected_fin_length. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
