\name{vdi_laminar_mean_nusselt_t}
\alias{vdi_laminar_mean_nusselt_t}
\alias{vdi_laminar_mean_nusselt_t_f32}
\title{vdi_laminar_mean_nusselt_t}
\description{
Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.
}
\usage{
vdi_laminar_mean_nusselt_t(re, pr, d_over_l)
vdi_laminar_mean_nusselt_t_f32(re, pr, d_over_l)
}
\arguments{
\item{re}{Input of vdi_laminar_mean_nusselt_t. See the README for its unit and limits.}
\item{pr}{Input of vdi_laminar_mean_nusselt_t. See the README for its unit and limits.}
\item{d_over_l}{Input of vdi_laminar_mean_nusselt_t. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
