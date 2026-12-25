\name{condensate_flow_per_width}
\alias{condensate_flow_per_width}
\alias{condensate_flow_per_width_f32}
\title{condensate_flow_per_width}
\description{
Tells how much liquid runs off one metre of plate width.
}
\usage{
condensate_flow_per_width(mean_coefficient, delta_t, length, latent_heat)
condensate_flow_per_width_f32(mean_coefficient, delta_t, length, latent_heat)
}
\arguments{
\item{mean_coefficient}{Input of condensate_flow_per_width. See the README for its unit and limits.}
\item{delta_t}{Input of condensate_flow_per_width. See the README for its unit and limits.}
\item{length}{Input of condensate_flow_per_width. See the README for its unit and limits.}
\item{latent_heat}{Input of condensate_flow_per_width. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
