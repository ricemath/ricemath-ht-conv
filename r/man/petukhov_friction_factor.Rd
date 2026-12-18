\name{petukhov_friction_factor}
\alias{petukhov_friction_factor}
\alias{petukhov_friction_factor_f32}
\title{petukhov_friction_factor}
\description{
Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.
}
\usage{
petukhov_friction_factor(re)
petukhov_friction_factor_f32(re)
}
\arguments{
\item{re}{Input of petukhov_friction_factor. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
