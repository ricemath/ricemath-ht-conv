\name{film_reynolds_number}
\alias{film_reynolds_number}
\alias{film_reynolds_number_f32}
\title{film_reynolds_number}
\description{
Tells whether the condensate film is smooth or has begun to form waves.
}
\usage{
film_reynolds_number(flow, liquid_viscosity)
film_reynolds_number_f32(flow, liquid_viscosity)
}
\arguments{
\item{flow}{Input of film_reynolds_number. See the README for its unit and limits.}
\item{liquid_viscosity}{Input of film_reynolds_number. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
