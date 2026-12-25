\name{nusselt_film_local_coefficient}
\alias{nusselt_film_local_coefficient}
\alias{nusselt_film_local_coefficient_f32}
\title{nusselt_film_local_coefficient}
\description{
Tells the local heat transfer coefficient of a condensing film at a given distance from the top.
}
\usage{
nusselt_film_local_coefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t)
nusselt_film_local_coefficient_f32(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t)
}
\arguments{
\item{rl}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{rv}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{ml}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{kl}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{cpl}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{hfg}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{st}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{g}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{x}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
\item{delta_t}{Input of nusselt_film_local_coefficient. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
