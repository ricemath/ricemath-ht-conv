\name{richardson_number}
\alias{richardson_number}
\alias{richardson_number_f32}
\title{richardson_number}
\description{
Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.
}
\usage{
richardson_number(gr, re)
richardson_number_f32(gr, re)
}
\arguments{
\item{gr}{Input of richardson_number. See the README for its unit and limits.}
\item{re}{Input of richardson_number. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
